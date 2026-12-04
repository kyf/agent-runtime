use super::super::{
    agent::{
        FunctionCall,
        tool::{Tool, init_tools},
        tools::ToolExecute,
    },
    model_providers::{
        openai::OpenAIModel,
        protocol::{LLMMessage, LLMRequest, LLMResponse, ModelProvider},
    },
};
use anyhow::{Error as AError, Result};
use std::env;
use tokio::sync::mpsc::Sender;
use tracing::*;

enum AgentStatus {
    Idle,
    Running,
}

pub struct Agent {
    status: AgentStatus,
    tx: Sender<String>,
    tools: Vec<Tool>,
}

impl Agent {
    pub(crate) fn new(tx: Sender<String>) -> Self {
        Self {
            status: AgentStatus::Idle,
            tx,
            tools: init_tools(),
        }
    }

    pub(crate) async fn task(&mut self, input: String) {
        // 理解任务: 判断当前指令是直接回复还是需要进行规划
        let mut msgs = vec![];
        msgs.push(LLMMessage::Assistant {
            content: Some("你好，有什么可以帮助你的吗？".to_string()),
            tool_calls: Vec::default(),
        });

        msgs.push(LLMMessage::User { content: input });

        'outer: loop {
            let Ok(resp) = self
                .request_llm(&msgs, &self.tools)
                .await
                .map_err(|err| error!("request llm failed: {:?}", err))
            else {
                return;
            };
            match resp.message {
                LLMMessage::Assistant {
                    content,
                    tool_calls,
                } => {
                    if tool_calls.is_empty()
                        && let Some(content) = content
                    {
                        if let Err(err) = self.tx.send(format!("{}", content)).await {
                            error!("task reply failed: {:?}", err);
                        }
                        break 'outer;
                    }

                    if tool_calls.len() > 0 {
                        for call in tool_calls {
                            let call_id = call.id;
                            let FunctionCall { name, arguments } = call.function;
                            info!("start call {name} ...");
                            let name_clone = name.clone();
                            if let Ok(ret) = self
                                .call_tool(name, arguments)
                                .await
                                .map_err(|err| error!("call tool [{name_clone}] failed: {:?}", err))
                            {
                                info!("call [{name_clone}] result is {ret}");
                                msgs.push(LLMMessage::Tool {
                                    tool_call_id: call_id,
                                    content: ret,
                                });
                                break 'outer;
                            }
                        }
                    }
                }
                _ => {}
            };
        }
    }

    async fn call_tool(&self, name: String, arguments: String) -> Result<String> {
        for t in self.tools.iter() {
            if t.name() == name {
                let ret = t.execute(&arguments).await?;
                return Ok(ret);
                //
            }
        }

        Ok(String::new())
    }

    async fn request_llm<'a>(&self, msgs: &[LLMMessage], tools: &[Tool]) -> Result<LLMResponse> {
        /*
        let mut msgs = vec![];
        msgs.push(LLMMessage::Assistant {
            content: Some("你好，有什么可以帮助你的吗？"),
            tool_calls: Vec::default(),
        });

        msgs.push(LLMMessage::User {
            content: "你帮我计算一下1+2等于几",
        });

        msgs.push(LLMMessage::Assistant {
            content: None,
            tool_calls: vec![ToolCall {
                id: "call_001",
                kind: ToolCallType::Function,
                function: FunctionCall {
                    name: "add",
                    arguments: "{\"a\":1,\"b\":2}",
                },
            }],
        });

        msgs.push(LLMMessage::Tool {
            content: "result is 3",
            tool_call_id: "call_001",
        });

        msgs.push(LLMMessage::Assistant {
            content: Some("1+2等于3呀"),
            tool_calls: Vec::default(),
        });

        let msg_str = serde_json::to_string_pretty(&msgs).unwrap();
        println!("{msg_str}");
        */

        // 根据配置读取当前的模型和key
        let args = env::vars();
        let mut model = String::new();
        let mut api_key = String::new();
        let mut base_url = String::new();
        const MODEL_BASE_URL: &str = "LLM_MODEL_BASE_URL";
        const MODEL_NAME_KEY: &str = "LLM_MODEL_NAME";
        const MODEL_API_KEY_KEY: &str = "LLM_MODEL_API_KEY";
        for (k, v) in args {
            if k == MODEL_NAME_KEY {
                model = v.clone();
            }
            if k == MODEL_API_KEY_KEY {
                api_key = v.clone();
            }
            if k == MODEL_BASE_URL {
                base_url = v.clone();
            }
        }

        if model.is_empty() || api_key.is_empty() || base_url.is_empty() {
            return Err(AError::msg("请配置大模型的环境变量"));
        }

        let req = LLMRequest {
            model: model.clone(), // gpt-6.1-terra
            messages: msgs,
            reasoning_effort: "none".to_string(),
            tools,
        };
        let cli = OpenAIModel::new(base_url, model, api_key);

        let resp = cli.generate(req).await.unwrap();

        Ok(resp)
    }
}
