#![allow(unused)]

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Func {
    name: String,
    arguments: String,
}

#[derive(Serialize, Deserialize)]
struct ToolCall {
    tool_call_id: String,
    #[serde(rename = "type")]
    _type: String,
    function: Func,
}

#[derive(Serialize, Deserialize)]
enum Role {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "tool")]
    Tool,
}

#[derive(Serialize, Deserialize)]
enum LLMMessage {
    #[serde(rename = "message")]
    UserMessage { role: Role, content: String },
    #[serde(rename = "message")]
    ToolMessage {
        role: Role,
        tool_call_id: String,
        content: String,
    },
    #[serde(rename = "message")]
    AssistantMessage {
        role: Role,
        content: Option<String>,
        tool_calls: Option<Vec<ToolCall>>,
    },
}

fn main() {
    let mut msgs = vec![];
    msgs.push(LLMMessage::AssistantMessage {
        role: Role::Assistant,
        content: Some("你好，有什么可以帮助你的吗？".to_string()),
        tool_calls: None,
    });

    msgs.push(LLMMessage::UserMessage {
        role: Role::User,
        content: "你帮我计算一下1+2等于几".to_string(),
    });

    msgs.push(LLMMessage::AssistantMessage {
        role: Role::Assistant,
        content: None,
        tool_calls: Some(vec![ToolCall {
            tool_call_id: "call_001".to_string(),
            _type: "function".to_string(),
            function: Func {
                name: "add".to_string(),
                arguments: "{\"a\":1,\"b\":2}".to_string(),
            },
        }]),
    });

    msgs.push(LLMMessage::ToolMessage {
        role: Role::Tool,
        content: "result is 3".to_string(),
        tool_call_id: "call_001".to_string(),
    });

    msgs.push(LLMMessage::AssistantMessage {
        role: Role::Assistant,
        content: Some("1+2等于3呀".to_string()),
        tool_calls: None,
    });

    let msg_str = serde_json::to_string_pretty(&msgs).unwrap();
    println!("{msg_str}");
}
