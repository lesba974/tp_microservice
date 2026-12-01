use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

#[derive(Serialize)]
pub struct NewTask {
    pub title: String,
    pub description: String,
    pub done: bool,
    pub owner_id: String,
}

#[derive(Deserialize)]
pub struct TaskDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub owner_id: String,
}

#[derive(Serialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub owner_id: String,
}

impl From<TaskDoc> for Task {
    fn from(d: TaskDoc) -> Self {
        Task {
            id: d.id.to_hex(),
            title: d.title,
            description: d.description,
            done: d.done,
            owner_id: d.owner_id,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateTask {
    pub title: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub description: Option<String>,
    pub done: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct Claims { pub sub: String, pub role: String, pub exp: usize }

pub fn validate_title(raw: &str) -> Result<String> {
    let title = raw.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("Le titre ne peut pas être vide".to_string()));
    }
    if title.chars().count() > 200 {
        return Err(AppError::BadRequest("Le titre dépasse 200 caractères".to_string()));
    }
    Ok(title.to_string())
}