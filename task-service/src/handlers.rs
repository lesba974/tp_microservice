use axum::{extract::{Path, State}, http::StatusCode, Json};
use futures_util::TryStreamExt;
use mongodb::{bson::{doc, oid::ObjectId}, options::ReturnDocument, Collection};

use crate::error::{AppError, Result};
use crate::models::*;
use crate::{auth::AuthUser, AppState};
use mongodb::bson::Document;

pub type Db = Collection<TaskDoc>;

pub async fn list_tasks(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Task>>> {
    let docs: Vec<TaskDoc> = state.col.find(scope(&user, doc! {})).await?.try_collect().await?;
    Ok(Json(docs.into_iter().map(Task::from).collect()))
}

pub async fn create_task(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>)> {
    let title = validate_title(&input.title)?;
    let new = NewTask {
        title,
        description: input.description,
        done: false,
        owner_id: user.id,
    };

    let res = state.col.clone_with_type::<NewTask>().insert_one(&new).await?;
    let id = res.inserted_id.as_object_id().ok_or(AppError::Internal)?;

    Ok((
        StatusCode::CREATED,
        Json(Task {
            id: id.to_hex(),
            title: new.title,
            description: new.description,
            done: new.done,
            owner_id: new.owner_id,
        }),
    ))
}

pub async fn get_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Task>> {
    let oid = ObjectId::parse_str(&id)?;
    let d = state.col.find_one(scope(&user, doc! { "_id": oid })).await?.ok_or(AppError::NotFound)?;
    Ok(Json(d.into()))
}

pub async fn update_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(input): Json<UpdateTask>,
) -> Result<Json<Task>> {
    let oid = ObjectId::parse_str(&id)?;

    let mut set = doc! {};
    if let Some(t) = input.title {
        set.insert("title", validate_title(&t)?);
    }
    if let Some(d) = input.description {
        set.insert("description", d);
    }
    if let Some(d) = input.done {
        set.insert("done", d);
    }
    if set.is_empty() {
        return Err(AppError::BadRequest("Rien à mettre à jour".to_string()));
    }

    let d = state
        .col
        .find_one_and_update(scope(&user, doc! { "_id": oid }), doc! { "$set": set })
        .return_document(ReturnDocument::After)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(d.into()))
}

pub async fn delete_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    let oid = ObjectId::parse_str(&id)?;
    let res = state.col.delete_one(scope(&user, doc! { "_id": oid })).await?;
    if res.deleted_count == 1 { Ok(StatusCode::NO_CONTENT) } else { Err(AppError::NotFound) }
}

fn scope(user: &AuthUser, mut filter: Document) -> Document {
    if user.role != "admin" {
        filter.insert("owner_id", user.id.as_str());
    }
    filter
}