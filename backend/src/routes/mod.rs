use axum::{Json, Router, routing::get};
use tower_http::services::ServeDir;

pub fn create_router() -> Router {
    let serve_dir = ServeDir::new("../frontend/build")
        .not_found_service(ServeDir::new("../frontend/build/index.html"));

    Router::new()
        .route("/api/hello", get(hello))
        .fallback_service(serve_dir)
}

async fn hello() -> Json<String> {
    Json("Hello world".to_string())
}
