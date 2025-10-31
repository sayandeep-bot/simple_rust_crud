use axum::{ Router, routing::{ get, post, put } };
use std::net::SocketAddr;
mod dbConnect;
mod models;

mod controller;
use controller::user_controller::{
    AppState,
    create_user,
    update_user,
    get_data,
    get_user,
    get_user_by_id,
    hello,
};

#[tokio::main]
async fn main() {
    let pool = dbConnect::connect_to_db().await;
    let state = AppState { pool };

    let app = Router::new()
        .route("/", get(hello))
        .route("/data", get(get_data))
        .route("/create_user", post(create_user))
        .route("/get_user", get(get_user))
        .route("/get_user/{id}", get(get_user_by_id))
        .route("/update_user/{id}", put(update_user))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("Server running at http://{addr}");

    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app).await.unwrap();
}
