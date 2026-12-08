use crate::internal::agent::{
    FunctionCall, Parameters, Property, PropertyType, ToolCall, ToolCallType,
};
use crate::internal::model_providers::protocol::{
    LLMError, LLMMessage, LLMRequest, LLMResponse, ModelProvider,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::result::Result as StdResult;
use tracing::*;

use super::super::HTTP_USER_AGENT;
use async_trait::async_trait;
use reqwest::Client;

pub struct OpenAIModel {
    base_url: String,
    api_key: String,
    model: String,
    http_cli: Client,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
    Assistant,
    System,
    Developer,
}

impl OpenAIModel {
    pub fn new(base_url: String, model: String, api_key: String) -> Self {
        let cli = Client::builder()
            .user_agent(HTTP_USER_AGENT)
            .build()
            .unwrap();
        Self {
            base_url,
            model,
            api_key,
            http_cli: cli,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
enum InputContentType {
    #[default]
    #[serde(rename = "input_text")]
    InputText,
    #[serde(rename = "output_text")]
    OutputText,
    #[serde(rename = "input_image")]
    Image,
    #[serde(rename = "input_file")]
    File,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct InputContent {
    #[serde(rename = "type")]
    kind: InputContentType,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    input_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    input_image: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct Input {
    role: Role,
    content: Vec<InputContent>,
}

#[derive(Serialize, Debug, Deserialize)]
pub(crate) struct Tool {
    #[serde(rename = "type")]
    kind: ToolCallType,
    name: String,
    description: String,
    parameters: Parameters,
}

#[derive(Debug, Serialize, Deserialize)]
struct Request {
    pub model: String,

    pub reasoning_effort: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<Input>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Tool>,
}

#[derive(Debug, Serialize, Deserialize)]
enum OutputContentType {
    #[serde(rename = "output_text")]
    Text,
}

#[derive(Debug, Serialize, Deserialize)]
struct OutputContent {
    #[serde(rename = "type")]
    kind: OutputContentType,
    text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Output {
    #[serde(rename = "type")]
    kind: String,
    id: String,

    status: Option<String>,
    // function call
    call_id: Option<String>,
    name: Option<String>,
    arguments: Option<String>,
    // text
    role: Option<String>,
    content: Option<Vec<OutputContent>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseError {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "source")]
    pub source: String,
    #[serde(rename = "request_id")]
    pub request_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Response {
    #[serde(rename = "output")]
    output: Option<Vec<Output>>,
    #[serde(rename = "error")]
    error: Option<ResponseError>,
    #[serde(flatten)]
    extra: HashMap<String, Value>,
}

#[async_trait]
impl ModelProvider for OpenAIModel {
    async fn generate<'a>(&self, req: LLMRequest<'a>) -> StdResult<LLMResponse, LLMError> {
        let mut input = vec![];
        let mut tools = vec![];

        for tool in req.tools {
            tools.push(Tool {
                name: tool.name.to_owned(),
                kind: tool.kind.clone(),
                description: tool.function.description.to_owned(),
                parameters: tool.function.parameters.clone(),
            });
        }

        for msg in req.messages {
            let (content, role) = match msg {
                LLMMessage::Assistant {
                    content,
                    tool_calls,
                } => {
                    if let Some(content) = content {
                        (
                            InputContent {
                                kind: InputContentType::OutputText,
                                text: content.to_owned(),
                                ..Default::default()
                            },
                            Role::Assistant,
                        )
                    } else {
                        continue;
                    }
                }
                LLMMessage::Tool {
                    tool_call_id,
                    content,
                } => (
                    InputContent {
                        kind: InputContentType::InputText,
                        text: content.to_owned(),
                        ..Default::default()
                    },
                    Role::Developer,
                ),
                LLMMessage::User { content } => (
                    InputContent {
                        kind: InputContentType::InputText,
                        text: content.to_owned(),
                        ..Default::default()
                    },
                    Role::User,
                ),
            };
            input.push(Input {
                role: role,
                content: vec![content],
            });
        }

        let r = Request {
            model: req.model,
            reasoning_effort: req.reasoning_effort,
            instructions: req.instruction,
            input: Some(input),
            tools,
        };

        debug!("{}", serde_json::to_string_pretty(&r).unwrap());
        //let uri = format!("{}/v1/chat/completions", self.base_url);
        let uri = format!("{}/v1/responses", self.base_url);
        let raw_resp = self
            .http_cli
            .post(uri)
            .bearer_auth(&self.api_key)
            .json(&r)
            .send()
            .await?
            .text()
            .await?;

        debug!("resp is {raw_resp:?}");

        let resp: Response = serde_json::from_str(&raw_resp)
            .map_err(|err| LLMError::InvalidResponse(format!("[{err}]{}", raw_resp)))?;

        if let Some(_) = resp.error {
            return Err(LLMError::Unknown(raw_resp));
        }

        let Some(output) = resp.output else {
            return Err(LLMError::Unknown(format!(
                "not found output, raw_resp is {:?}",
                raw_resp
            )));
        };
        // 获取内容
        let mut content = String::new();
        let mut tool_calls = vec![];
        for item in output {
            if &item.kind == "function_call" {
                tool_calls.push(ToolCall {
                    id: item.call_id.unwrap_or("".to_string()),
                    kind: ToolCallType::Function,
                    function: FunctionCall {
                        name: item.name.unwrap_or("".to_string()),
                        arguments: item.arguments.unwrap_or("".to_string()),
                    },
                });
            }

            if &item.kind == "message" {
                content = {
                    if let Some(con) = item.content {
                        con.get(0).unwrap().text.to_owned()
                    } else {
                        "".to_string()
                    }
                };
            }
        }

        debug!("return content is {content}, tool calls is {tool_calls:?}");
        let res = LLMResponse {
            message: LLMMessage::Assistant {
                content: Some(content),
                tool_calls: tool_calls,
            },
        };

        Ok(res)
    }
}
