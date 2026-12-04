use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::internal::agent::{ToolExecute, Weather};

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ToolCallType {
    Function,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ToolCallType,
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ParameterType {
    Object,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PropertyType {
    Integer,
    String,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Property {
    #[serde(rename = "type")]
    pub kind: PropertyType,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Parameters {
    #[serde(rename = "type")]
    pub kind: ParameterType,
    pub properties: HashMap<String, Property>,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Function {
    name: String,
    description: String,
    parameters: Parameters,
}

#[derive(Serialize, Debug)]
pub(crate) struct Tool {
    #[serde(rename = "type")]
    kind: ToolCallType,
    function: Function,
    #[serde(skip)]
    tool: Box<dyn ToolExecute + 'static>,
}

impl Tool {
    pub fn load<T: ToolExecute + 'static>(ins: T) -> Self {
        Self {
            kind: ToolCallType::Function,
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
