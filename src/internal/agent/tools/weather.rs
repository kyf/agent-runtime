//"https://wttr.in/wuhan?format=3"
use anyhow::Result;
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::*;

use crate::internal::agent::{ParameterType, Parameters, Property, PropertyType, ToolExecute};

#[derive(Debug)]
pub struct Weather {
    http_cli: Client,
}

impl Weather {
    pub fn new() -> Self {
        let cli = Client::builder().build().unwrap();
        Self { http_cli: cli }
    }
}

#[derive(Deserialize)]
struct Location {
    name: String,
}

#[async_trait]
impl ToolExecute for Weather {
    async fn execute<'a>(&self, input: &'a str) -> Result<String> {
        let loc: Location = serde_json::from_str(input)?;

        let uri = format!("https://wttr.in/{}?format=3", loc.name);
        info!("weather uri is {uri}");
        let ret = self.http_cli.get(uri).send().await?.text().await?;
        Ok(ret)
    }

    fn name(&self) -> String {
        "query_weather".to_string()
    }

    fn description(&self) -> String {
        "查询指定城市的天气".to_string()
    }

    fn parameters(&self) -> Parameters {
        let mut properties = HashMap::new();
        properties.insert(
            String::from("name"),
            Property {
                kind: PropertyType::String,
            },
        );

        Parameters {
            kind: ParameterType::Object,
            properties,
        }
    }
}
