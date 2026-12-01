use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use std::result::Result as StdResult;

pub enum AppError {
    BadRequest(String),
    Unauthorized,
    NotFound,
    Internal,
}

pub type Result<T> = StdResult<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Authentification requise".to_string()),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Task introuvable".to_string()),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne".to_string()),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

// Erreur MongoDB -> 500 
impl From<mongodb::error::Error> for AppError {
    fn from(e: mongodb::error::Error) -> Self {
        eprintln!("Erreur MongoDB : {e}");
        AppError::Internal
    }
}

// ObjectId mal formé -> 400
impl From<mongodb::bson::oid::Error> for AppError {
    fn from(_: mongodb::bson::oid::Error) -> Self {
        AppError::BadRequest("Identifiant invalide".to_string())
    }
}