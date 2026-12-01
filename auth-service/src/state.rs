use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use jsonwebtoken::EncodingKey;
use mongodb::Collection;

use crate::models::UserDoc;

pub struct Config {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

impl Config {
    pub fn from_env() -> Result<Config, std::env::VarError> {
        Ok(Config {
            client_id: std::env::var("GOOGLE_CLIENT_ID")?,
            client_secret: std::env::var("GOOGLE_CLIENT_SECRET")?,
            redirect_uri: std::env::var("REDIRECT_URI")
                .unwrap_or_else(|_| "http://localhost:4000/callback".to_string()),
        })
    }
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub key: Arc<EncodingKey>,
    pub users: Collection<UserDoc>,
    pub http: reqwest::Client,
    pub states: Arc<Mutex<HashSet<String>>>, 
}