use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::internal::agent::{ToolExecute, Weather};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ToolCallType {
    Function,
}

impl ToString for ToolCallType {
    fn to_string(&self) -> String {
        let s = match self {
            Self::Function => "function",
        };

        s.to_string()
    }
}

impl From<String> for ToolCallType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "function" => Self::Function,
            _ => Self::Function,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ToolCallType,
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ParameterType {
    Object,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PropertyType {
    Integer,
    String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Property {
    #[serde(rename = "type")]
    pub kind: PropertyType,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Parameters {
    #[serde(rename = "type")]
    pub kind: ParameterType,
    pub properties: HashMap<String, Property>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Function {
    pub name: String,
    pub description: String,
    pub parameters: Parameters,
}

#[derive(Serialize, Debug)]
pub(crate) struct Tool {
    #[serde(rename = "type")]
    pub kind: ToolCallType,
    pub function: Function,
    pub name: String,
    #[serde(skip)]
    tool: Box<dyn ToolExecute + 'static>,
}

impl Tool {
    pub fn load<T: ToolExecute + 'static>(ins: T) -> Self {
        Self {
            kind: ToolCallType::Function,
            name: ins.name(),
            function: Function {
                name: ins.name(),
                description: ins.description(),
                parameters: ins.parameters(),
            },
            tool: Box::new(ins),
        }
    }

    pub fn name(&self) -> String {
        self.tool.name()
    }

    pub async fn execute(&self, arguments: &str) -> Result<String> {
        let ret = self.tool.execute(arguments).await?;
        Ok(ret)
    }
}

pub fn init_tools() -> Vec<Tool> {
    let ins = Tool::load(Weather::new());
    vec![ins]
}
