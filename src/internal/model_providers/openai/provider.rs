use crate::internal::agent::ToolExecute;

use super::super::{
    HTTP_USER_AGENT,
    protocol::{LLMError, LLMMessage, LLMRequest, LLMResponse, ModelProvider},
};
use async_trait::async_trait;
use reqwest::Client;
use std::result::Result as StdResult;
use tracing::*;

pub struct OpenAIModel {
    base_url: String,
    api_key: String,
    model: String,
    http_cli: Client,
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

use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
pub struct UsageCompletionTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoning_tokens: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsagePromptTokensDetails {
    #[serde(rename = "cached_tokens")]
    pub cached_tokens: i64,
    #[serde(rename = "cache_write_tokens")]
    pub cache_write_tokens: i64,
    #[serde(rename = "cache_creation_input_tokens")]
    pub cache_creation_input_tokens: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Usage {
    #[serde(rename = "prompt_tokens")]
    pub prompt_tokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completion_tokens: i64,
    #[serde(rename = "total_tokens")]
    pub total_tokens: i64,
    #[serde(rename = "prompt_tokens_details")]
    pub prompt_tokens_details: UsagePromptTokensDetails,
    #[serde(rename = "completion_tokens_details")]
    pub completion_tokens_details: UsageCompletionTokensDetails,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChoicesMessage {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "role")]
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Choice {
    #[serde(rename = "finish_reason")]
    pub finish_reason: String,
    #[serde(rename = "index")]
    pub index: i64,
    #[serde(rename = "message")]
    pub message: ChoicesMessage,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseError {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "message_zh")]
    pub message_zh: Option<String>,
    #[serde(rename = "param")]
    pub param: String,
    #[serde(rename = "source")]
    pub source: String,
    #[serde(rename = "request_id")]
    pub request_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    #[serde(rename = "choices")]
    pub choices: Option<Vec<Choice>>,
    #[serde(rename = "created")]
    pub created: Option<i64>,
    #[serde(rename = "id")]
    pub id: Option<String>,
    #[serde(rename = "model")]
    pub model: Option<String>,
    #[serde(rename = "object")]
    pub object: Option<String>,
    #[serde(rename = "usage")]
    pub usage: Option<Usage>,
    #[serde(rename = "error")]
    pub error: Option<ResponseError>,
}

#[async_trait]
impl ModelProvider for OpenAIModel {
    async fn generate<'a>(&self, req: LLMRequest<'a>) -> StdResult<LLMResponse, LLMError> {
        let r = req;

        info!("{}", serde_json::to_string_pretty(&r).unwrap());
        let uri = format!("{}/v1/chat/completions", self.base_url);
        //let uri = format!("{}/v1/responses", self.base_url);
        let raw_resp = self
            .http_cli
            .post(uri)
            .bearer_auth(&self.api_key)
            .json(&r)
            .send()
            .await?
            .text()
            .await?;

        info!("resp is {raw_resp:?}");

        let resp: Response = serde_json::from_str(&raw_resp)
            .map_err(|err| LLMError::InvalidResponse(format!("[{err}]{}", raw_resp)))?;

        if let Some(_) = resp.error {
            return Err(LLMError::Unknown(raw_resp));
        }

        let Some(choices) = resp.choices else {
            return Err(LLMError::Unknown(format!(
                "not found choices, raw_resp is {:?}",
                raw_resp
            )));
        };
        // 获取内容
        let content = choices.get(0).map(|item| item.message.content.clone());
        let res = LLMResponse {
            message: LLMMessage::Assistant {
                content,
                tool_calls: Vec::new(),
            },
        };
        Ok(res)
    }
}
