use crate::internal::agent::ToolExecute;

use super::super::agent::{Tool, ToolCall};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::result::Result as StdResult;
use thiserror::Error;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase", tag = "role")]
pub(crate) enum LLMMessage {
    User {
        content: String,
    },
    Tool {
        tool_call_id: String,
        content: String,
    },
    Assistant {
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<ToolCall>,
    },
}

impl LLMMessage {
    #[allow(unused)]
    pub fn role(&self) -> String {
        match self {
            Self::Assistant {
                content,
                tool_calls,
            } => "assistant".to_string(),
            Self::Tool {
                tool_call_id,
                content,
            } => "tool".to_string(),
            Self::User { content } => "user".to_string(),
        }
    }
}

#[derive(Serialize, Debug)]
pub(crate) struct LLMRequest<'a> {
    pub model: String,
    pub instruction: Option<String>,
    pub reasoning_effort: Option<String>,
    pub messages: &'a [LLMMessage],
    pub tools: &'a [Tool],
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct LLMResponse {
    pub message: LLMMessage,
}

#[derive(Debug, Error)]
pub(crate) enum LLMError {
    #[error("llm network error")]
    NetworkError,
    #[error("llm request timeout")]
    Timeout,
    #[error("llm server failed: {0}")]
    ServerError(String),
    #[error("authentication failed")]
    AuthenticationError,
    #[error("llm request rate limit")]
    RateLimit,
    #[error("llm response invalid: {0}")]
    InvalidResponse(String),
    #[error("llm request request is invalid: {0}")]
    BadRequest(String),
    #[error("llm request unknown error: {0}")]
    Unknown(String),
}

impl From<reqwest::Error> for LLMError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            return LLMError::Timeout;
        }

        let Some(status) = e.status() else {
            return LLMError::Unknown(e.to_string());
        };
        let msg = format!("[{}]{}", status.as_str(), e.to_string());
        if status.is_server_error() {
            return LLMError::ServerError(msg);
        }
        if status.is_client_error() {
            return LLMError::BadRequest(msg);
        }

        return LLMError::ServerError(msg);
    }
}

#[async_trait]
pub(crate) trait ModelProvider: Send + Sync {
    async fn generate<'a>(&self, _: LLMRequest<'a>) -> StdResult<LLMResponse, LLMError>;
}
