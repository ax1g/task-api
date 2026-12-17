use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::list_tasks::ListTasks;
use crate::models::{create_task::CreateTask, task::Task};

pub async fn create_task(
    State(pool): State<PgPool>,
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
            RETURNING id, title, description, completed
        "#,
        Uuid::new_v4(),
        payload.title,
        payload.description,
    )
    .fetch_one(&pool)
    .await
    .map_err(|err| {
        eprintln!("Failed to create task: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn list_tasks(
    State(pool): State<PgPool>,
    Query(params): Query<ListTasks>,
) -> Result<Json<Vec<Task>>, StatusCode> {
    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let offset = params.offset.unwrap_or(0).max(0);

    let tasks = sqlx::query_as!(
        Task,
        r#"
        SELECT id, title, description, completed
        FROM tasks
        ORDER BY created_at DESC, id DESC
        LIMIT $1 OFFSET $2
        "#,
        limit,
        offset
    )
    .fetch_all(&pool)
    .await
    .map_err(|err| {
        eprintln!("Failed to list tasks: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(tasks))
}

pub async fn get_task(
    State(pool): State<PgPool>,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<Task>, StatusCode> {
    let task = sqlx::query_as!(
        Task,
        r#"
            SELECT id, title, description, completed
            FROM tasks
            where id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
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
