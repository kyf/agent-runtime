#![allow(unused)]

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Func {
    name: String,
    arguments: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ToolCallType {
    Function,
}

#[derive(Serialize, Deserialize)]
struct ToolCall {
    id: String,
    #[serde(rename = "type")]
    kind: ToolCallType,
    function: Func,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase", tag = "role")]
enum LLMMessage {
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
        #[serde(skip_serializing_if = "Option::is_none")]
        tool_calls: Option<Vec<ToolCall>>,
    },
}

fn main() {
    let mut msgs = vec![];
    msgs.push(LLMMessage::Assistant {
        content: Some("你好，有什么可以帮助你的吗？".to_string()),
        tool_calls: None,
    });

    msgs.push(LLMMessage::User {
        content: "你帮我计算一下1+2等于几".to_string(),
    });

    msgs.push(LLMMessage::Assistant {
        content: None,
        tool_calls: Some(vec![ToolCall {
            id: "call_001".to_string(),
            kind: ToolCallType::Function,
            function: Func {
                name: "add".to_string(),
                arguments: "{\"a\":1,\"b\":2}".to_string(),
            },
        }]),
    });

    msgs.push(LLMMessage::Tool {
        content: "result is 3".to_string(),
        tool_call_id: "call_001".to_string(),
    });

    msgs.push(LLMMessage::Assistant {
        content: Some("1+2等于3呀".to_string()),
        tool_calls: None,
    });

    let msg_str = serde_json::to_string_pretty(&msgs).unwrap();
    println!("{msg_str}");
}
