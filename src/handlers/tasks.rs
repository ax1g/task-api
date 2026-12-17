use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use uuid::Uuid;

use crate::models::list_tasks::ListTasks;
use crate::models::update_task::UpdateTask;
use crate::models::{create_task::CreateTask, task::Task};
use crate::state::AppState;

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), StatusCode> {
    if payload.title.trim().is_empty() || payload.title.len() > 255 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let task = sqlx::query_as!(
        Task,
        r#"
            INSERT INTO tasks (id, title, description)
            VALUES ($1, $2, $3)
            RETURNING id, title, description, completed, created_at, updated_at
        "#,
        Uuid::new_v4(),
        payload.title,
        payload.description,
    )
    .fetch_one(&state.db)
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

    let tasks = sqlx::query_as!(
        Task,
        r#"
        SELECT id, title, description, completed, created_at, updated_at
        FROM tasks
        ORDER BY created_at DESC, id DESC
        LIMIT $1 OFFSET $2
        "#,
        limit,
        offset
    )
    .fetch_all(&state.db)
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
    let task = sqlx::query_as!(
        Task,
        r#"
            SELECT id, title, description, completed, created_at, updated_at
            FROM tasks
            where id = $1
        "#,
        id
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|err| {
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
    if payload
        .title
        .as_ref()
        .is_some_and(|title| title.trim().is_empty() || title.len() > 255)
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

    let task = sqlx::query_as!(
        Task,
        r#"
            UPDATE tasks
            SET
                title = COALESCE($2, title),
                description = COALESCE($3, description),
                completed = COALESCE($4, completed),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, title, description, completed, created_at, updated_at
            "#,
        id,
        payload.title,
        payload.description,
        payload.completed,
    )
    .fetch_optional(&state.db)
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
    let result = sqlx::query!("DELETE FROM tasks WHERE id = $1", id)
        .execute(&state.db)
        .await
        .map_err(|err| {
            eprintln!("Failed to delete task: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
