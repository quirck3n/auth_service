use axum::{response::Json};
use crate::models::user::{RegisterRequest, MessageResponse};
use axum::extract::State;
use std::sync::Arc;
use crate::db::Db;
use bcrypt::{hash, DEFAULT_COST};
use crate::requests::insert::insert_user;

pub async fn register(
    State(pool): State<Arc<Db>>,
    Json(payload): Json<RegisterRequest>
) -> Json<MessageResponse> {
    // let email = payload.email;
    // let pass = payload.password;

    let password_hash = hash(&payload.password, DEFAULT_COST).unwrap();


    let _ = insert_user(&pool, &payload.email, &password_hash).await;
    Json(MessageResponse{message: format!("User registered successfully.")})
}

pub async fn auth() -> Json<MessageResponse> {
    Json(MessageResponse{message: "auth work".to_string()})
}

pub async fn me() -> Json<MessageResponse> {
    Json(MessageResponse{message: "me work".to_string()})
}