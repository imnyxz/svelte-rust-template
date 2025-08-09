use crate::errors::ResultDiscardExt;
use errors::{Error, Result};
use routes::create_router;

mod errors;
mod routes;

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(e) = dotenv::dotenv() {
        eprintln!("Failed to load .env file: {}", e);
    }

    let app = create_router();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app)
        .await
        .disc("Error starting server")?;
    Ok(())
}
