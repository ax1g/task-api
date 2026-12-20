use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;

use crate::state::AppState;
use crate::tasks::models::{CreateTask, ListTasks, Task, UpdateTask};
use crate::tasks::repository;

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), StatusCode> {
    let mut payload = payload;
    payload.title = payload.title.trim().to_owned();
    if payload.title.is_empty() || payload.title.chars().count() > 255 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let task = repository::create(&state.db, payload)
        .await
        .map_err(|err| {
            eprintln!("Failed to create task: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn list_tasks(
    State(state): State<AppState>,
    Query(params): Query<ListTasks>,
) -> Result<Json<Vec<Task>>, StatusCode> {
    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let offset = params.offset.unwrap_or(0).max(0);

    let tasks = repository::list(&state.db, limit, offset)
        .await
        .map_err(|err| {
            eprintln!("Failed to list tasks: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(tasks))
}

pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<Task>, StatusCode> {
    let task = repository::get_by_id(&state.db, id).await.map_err(|err| {
        eprintln!("Failed to retrieve: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    match task {
        Some(task) => Ok(Json(task)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, (StatusCode, &'static str)> {
    let mut payload = payload;

    if let Some(title) = payload.title.as_mut() {
        *title = title.trim().to_owned();
    }

    if payload
        .title
        .as_ref()
        .is_some_and(|title| title.trim().is_empty() || title.chars().count() > 255)
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Title must not be empty or exceed 255 characters",
        ));
    }

    if payload.title.is_none() && payload.description.is_none() && payload.completed.is_none() {
        return Err((
            StatusCode::BAD_REQUEST,
            "At least one field must be provided",
        ));
    }

    let task = repository::update(&state.db, id, payload)
        .await
        .map_err(|err| {
            eprintln!("Failed to update task: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update task")
        })?;

    match task {
        Some(task) => Ok(Json(task)),
        None => Err((StatusCode::NOT_FOUND, "Not found")),
    }
}

pub async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
) -> Result<StatusCode, StatusCode> {
    let result = repository::delete(&state.db, id).await.map_err(|err| {
        eprintln!("Failed to delete task: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if !result {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
