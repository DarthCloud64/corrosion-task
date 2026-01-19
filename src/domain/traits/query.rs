use std::error::Error;

use async_trait::async_trait;

pub trait Query: Send + Sync {
    type Result: Send;
}

#[async_trait]
pub trait QueryHandler<Q: Query>: Send + Sync {
    async fn handle(&self, query: Q) -> Result<Q::Result, Box<dyn Error + Send + Sync>>;
}
