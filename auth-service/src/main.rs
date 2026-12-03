mod error;
mod models;
mod routes;
mod state;

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use axum::{routing::get, Router};
use jsonwebtoken::EncodingKey;
use mongodb::{bson::doc, Client, Collection};
use tokio::net::TcpListener;

use models::UserDoc;
use state::{AppState, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let config = Config::from_env()?;

    let key_path = std::env::var("JWT_PRIVATE_KEY_PATH")
        .unwrap_or_else(|_| "private.pem".to_string());
    let key = EncodingKey::from_rsa_pem(&std::fs::read(key_path)?)?;

    let uri = std::env::var("MONGO_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let client = Client::with_uri_str(&uri).await?;
    client.database("admin").run_command(doc! { "ping": 1 }).await?;
    let users: Collection<UserDoc> = client.database("auth").collection("users");

    let state = AppState {
        config: Arc::new(config),
        key: Arc::new(key),
        users,
        http: reqwest::Client::new(),
        states: Arc::new(Mutex::new(HashSet::new())),
    };

    let mut app = Router::new()
        .route("/login", get(routes::login))
        .route("/callback", get(routes::callback));

    if std::env::var("DEV_LOGIN").as_deref() == Ok("true") {
        println!("ATTENTION : /dev-login est activé (mode démonstration uniquement)");
        app = app.route("/dev-login", get(routes::dev_login));
    }

let app = app.with_state(state);

    let listener = TcpListener::bind("0.0.0.0:4000").await?;
    println!("Auth service sur http://localhost:4000");
    axum::serve(listener, app).await?;

    Ok(())
}