// declare modules
pub mod domain;
pub mod infrastructure;
pub mod schema;

// usings
use axum::Router;

#[tokio::main]
async fn main() {
    let app = Router::new();
}
