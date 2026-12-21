use axum::{Json, extract::State, http::StatusCode};
use tower_sessions::Session;
use validator::Validate;

use crate::{
    auth::{
        extractors::AuthenticatedUser,
        models::{LoginRequest, RegisterRequest, User},
        password, repository,
        session::USER_ID_KEY,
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

pub async fn login(
    State(state): State<AppState>,
    session: Session,
    Json(mut payload): Json<LoginRequest>,
) -> Result<StatusCode, StatusCode> {
    // Normalize email.
    payload.email = payload.email.trim().to_ascii_lowercase();

    // Validate input.
    payload.validate().map_err(|_| StatusCode::BAD_REQUEST)?;

    // Find credentials.
    let credentials = repository::find_by_email(&state.db, &payload.email)
        .await
        .map_err(|err| {
            eprintln!("Failed to retrieve user credentials: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let Some(credentials) = credentials else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    // Verify password outside Tokio's async worker.
    let submitted_password = payload.password;
    let stored_hash = credentials.password_hash;

    let is_valid = tokio::task::spawn_blocking(move || {
        password::verify_password(&submitted_password, &stored_hash).is_ok()
    })
    .await
    .map_err(|err| {
        eprintln!("Password verification task failed: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if !is_valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Rotate session ID after successful authentication.
    session.cycle_id().await.map_err(|err| {
        eprintln!("Failed to rotate session ID: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Attach authenticated identity to the session.
    session
        .insert(USER_ID_KEY, credentials.id)
        .await
        .map_err(|err| {
            eprintln!("Failed to update session: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> Result<Json<User>, StatusCode> {
    let user = repository::find_by_id(&state.db, auth.id)
        .await
        .map_err(|err| {
            eprintln!("Failed to retrieve authenticated user: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match user {
        Some(user) => Ok(Json(user)),
        None => Err(StatusCode::UNAUTHORIZED),
    }
}

pub async fn logout(session: Session) -> Result<StatusCode, StatusCode> {
    session.flush().await.map_err(|err| {
        eprintln!("Failed to terminate session: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(StatusCode::NO_CONTENT)
}
