use axum::{
    routing::get,
    routing::post,
    Router
};
use std::sync::Arc;

mod handlers;
mod models;
mod db;
mod requests;
mod error;

use handlers::auth::{register, auth, me};
use db::init_db;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = init_db(&database_url).await;
    let pool = Arc::new(pool);

    let router = app(pool);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3001".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

fn app(pool: Arc<db::Db>) -> Router {
    Router::new()
    .route("/register", post(register))
    .route("/auth", post(auth))
    .route("/me", get(me))
    .with_state(pool)
}