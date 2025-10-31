use axum::{ Json, extract::{ State, Path } };
use sqlx::PgPool;
use serde::{ Serialize, Deserialize };
use uuid::Uuid;

use crate::models::{ CreateUser, User };

#[derive(Serialize)]
pub struct Message {
    msg: String,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

#[derive(Deserialize)]
pub struct UpdateUserPayload {
    pub name: String,
}

pub async fn hello() -> Json<Message> {
    Json(Message { msg: format!("Hello from Axum!") })
}


pub async fn get_data(State(state): State<AppState>) -> Json<Message> {
    let row: (i32,) = sqlx::query_as("SELECT 11 + 1").fetch_one(&state.pool).await.unwrap();

    Json(Message {
        msg: format!("Hello from Axum + Postgres! 11+1={}", row.0),
    })
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>
) -> Json<User> {
    let user = sqlx
        ::query_as::<_, User>(
            "INSERT INTO users (name) VALUES ($1)
         RETURNING id, name, created_at"
        )
        .bind(&payload.name)
        .fetch_one(&state.pool).await
        .expect("Failed to insert user");

    Json(user)
}

pub async fn get_user(State(state): State<AppState>) -> Json<Vec<User>> {
    let users = sqlx
        ::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&state.pool).await
        .unwrap();

    Json(users)
}

pub async fn get_user_by_id(State(state): State<AppState>, Path(id): Path<Uuid>) -> Json<User> {
    let user = sqlx
        ::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&state.pool).await
        .unwrap();

    Json(user)
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserPayload>
) -> Json<User> {
    let user = sqlx
        ::query_as::<_, User>(
            "ALTER TABLE users SET name = $1 WHERE id = $2 RETURNING id, name, created_at"
        )
        .bind(&payload.name)
        .bind(id)
        .fetch_one(&state.pool).await
        .unwrap();

    Json(user)
}
