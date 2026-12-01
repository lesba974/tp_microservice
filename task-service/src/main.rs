mod auth;
mod error;
mod handlers;
mod models;

use axum::{routing::get, Router};
use handlers::*;
use jsonwebtoken::DecodingKey;
use mongodb::{bson::doc, Client};
use tokio::net::TcpListener;

#[derive(Clone)]
pub struct AppState {
    pub col: Db,
    pub jwt_key: DecodingKey,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let uri = std::env::var("MONGO_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let client = Client::with_uri_str(&uri).await?;
    client.database("admin").run_command(doc! { "ping": 1 }).await?;
    let col: Db = client.database("todo").collection("tasks");

    let path = std::env::var("JWT_PUBLIC_KEY_PATH")
        .unwrap_or_else(|_| "public.pem".to_string());
    let jwt_key = DecodingKey::from_rsa_pem(&std::fs::read(path)?)?;

    let state = AppState { col, jwt_key };

    let app = Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task).patch(update_task).delete(delete_task))
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    println!("Serveur sur http://localhost:3000");
    axum::serve(listener, app).await?;

    Ok(())
}