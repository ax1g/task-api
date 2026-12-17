use sqlx::PgPool;
use uuid::Uuid;

use crate::tasks::models::{CreateTask, Task, UpdateTask};

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as!(
        Task,
        r#"
        SELECT id, title, description, completed, created_at, updated_at
        FROM tasks
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn list(pool: &PgPool, limit: i64, offset: i64) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as!(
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
    .fetch_all(pool)
    .await
}

pub async fn create(pool: &PgPool, payload: CreateTask) -> Result<Task, sqlx::Error> {
    sqlx::query_as!(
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
    .fetch_one(pool)
    .await
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    payload: UpdateTask,
) -> Result<Option<Task>, sqlx::Error> {
    let description_provided = payload.description.is_some();
    let description = payload.description.flatten();

    sqlx::query_as!(
        Task,
        r#"
        UPDATE tasks
        SET
            title = COALESCE($2, title),
            description = CASE
                WHEN $3 THEN $4
                ELSE description
            END,
            completed = COALESCE($5, completed),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, title, description, completed, created_at, updated_at
        "#,
        id,
        payload.title,
        description_provided,
        description,
        payload.completed,
    )
    .fetch_optional(pool)
    .await
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!("DELETE FROM tasks WHERE id = $1", id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}
