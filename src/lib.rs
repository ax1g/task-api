pub mod db;
pub mod state;

pub mod auth;
pub mod tasks;

use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;
use tower_sessions_sqlx_store::PostgresStore;

use crate::auth::{
    handler::{login, logout, me, register},
    session,
};
use crate::state::AppState;
use crate::tasks::handler::{create_task, delete_task, get_task, list_tasks, update_task};

async fn health_check() -> &'static str {
    "Task API is running!"
}

pub fn build_app(pool: PgPool, session_store: PostgresStore, secure_cookie: bool) -> Router {
    let state = AppState { db: pool };

    Router::new()
        .route("/health", get(health_check))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/me", get(me))
        .route("/auth/logout", post(logout))
        .route("/tasks", post(create_task).get(list_tasks))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .with_state(state)
        .layer(session::layer(session_store, secure_cookie))
}
