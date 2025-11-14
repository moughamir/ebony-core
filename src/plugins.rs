use anyhow::Result;
use serde_json::Value;
pub trait Plugin: Send + Sync {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn on_load(&mut self) -> Result<()>;
    fn on_unload(&mut self) -> Result<()>;
    fn handle(&mut self, cmd: &str, payload: Value) -> Result<Value>;
}
