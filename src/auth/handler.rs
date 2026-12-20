use axum::{Json, extract::State, http::StatusCode};
use validator::Validate;

use crate::{
    auth::{
        models::{RegisterRequest, User},
        password, repository,
    },
    state::AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(mut payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    // Normalize email
    payload.email = payload.email.trim().to_ascii_lowercase();

    // Validate input
    payload.validate().map_err(|_| StatusCode::BAD_REQUEST)?;

    // Hash password outside tokio async worker
    let password = payload.password;

    let password_hash = tokio::task::spawn_blocking(move || password::hash_password(&password))
        .await
        .map_err(|err| {
            eprintln!("Password hashing task failed: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map_err(|err| {
            eprintln!("Password hashing failed: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Persist User
    match repository::create(&state.db, &payload.email, &password_hash).await {
        Ok(user) => Ok((StatusCode::CREATED, Json(user))),
        Err(sqlx::Error::Database(err))
            if err.is_unique_violation() && err.constraint() == Some("users_email_key") =>
        {
            Err(StatusCode::CONFLICT)
        }

        Err(err) => {
            eprintln!("Failed to register user: {err}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
