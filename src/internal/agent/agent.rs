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
    history: Vec<LLMMessage>,
}

impl Agent {
    pub(crate) fn new(tx: Sender<String>) -> Self {
        Self {
            status: AgentStatus::Idle,
            tx,
            tools: init_tools(),
            history: Vec::new(),
        }
    }

    pub(crate) async fn task(&mut self, input: String) {
        // 理解任务: 判断当前指令是直接回复还是需要进行规划
        self.history.push(LLMMessage::User { content: input });

        'outer: loop {
            let Ok(resp) = self
                .request_llm(&self.history, &self.tools)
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
                        self.history.push(LLMMessage::Assistant {
                            content: Some(content),
                            tool_calls: Vec::new(),
                        });
                        break 'outer;
                    }

                    if tool_calls.len() > 0 {
                        // 把当前tool calling也加入到history中
                        let tool_calls_clone = tool_calls.iter().map(|item| item.clone()).collect();
                        self.history.push(LLMMessage::Assistant {
                            content: None,
                            tool_calls: tool_calls_clone,
                        });
                        for call in tool_calls {
                            let call_id = call.id;
                            let FunctionCall { name, arguments } = call.function;
                            debug!("start call {name} ...");
                            let name_clone = name.clone();

                            match self
                                .call_tool(name, arguments)
                                .await
                                .map_err(|err| error!("call tool [{name_clone}] failed: {:?}", err))
                            {
                                Ok(ret) => {
                                    debug!("call [{name_clone}] result is {ret}");
                                    self.history.push(LLMMessage::Tool {
                                        tool_call_id: call_id,
                                        content: ret,
                                    });
                                }
                                Err(err) => {
                                    // 失败的tool execute结果也放到history中,暂时先不增加tool retry机制
                                    self.history.push(LLMMessage::Tool {
                                        tool_call_id: call_id,
                                        content: format!(
                                            "call tool [{name_clone}] failed: {:?}",
                                            err
                                        ),
                                    });
                                }
                            };
                        }
                        continue 'outer;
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
            }
        }

        Ok(String::new())
    }

    async fn request_llm<'a>(&self, msgs: &[LLMMessage], tools: &[Tool]) -> Result<LLMResponse> {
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
            instruction: None,
            messages: msgs,
            reasoning_effort: Some("high".to_string()),
            tools,
        };
        let cli = OpenAIModel::new(base_url, model, api_key);

        let resp = cli.generate(req).await.unwrap();

        Ok(resp)
    }
}
