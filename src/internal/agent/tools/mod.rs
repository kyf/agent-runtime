mod weather;

use anyhow::Result;
use async_trait::async_trait;
use std::fmt::Debug;
pub use weather::*;

use crate::internal::agent::Parameters;

#[async_trait]
pub trait ToolExecute: Sync + Send + Debug {
    async fn execute<'a>(&self, arguments: &'a str) -> Result<String>;

    fn name(&self) -> String;

    fn description(&self) -> String;

    fn parameters(&self) -> Parameters;
}
