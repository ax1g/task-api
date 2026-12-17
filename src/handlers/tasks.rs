use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;
use uuid::Uuid;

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
