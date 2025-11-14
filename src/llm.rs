use anyhow::Result;
#[async_trait::async_trait]
pub trait LLMBridge: Send + Sync {
    async fn embed(&self, text: &str) -> Result<Vec<f32>>;
    async fn summarize(&self, text: &str) -> Result<String>;
}
