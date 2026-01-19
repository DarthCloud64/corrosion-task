use async_trait::async_trait;
use std::error::Error;

pub trait Command: Send + Sync {
    type Result: Send;
}

#[async_trait]
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, command: C) -> Result<C::Result, Box<dyn Error + Send + Sync>>;
}
