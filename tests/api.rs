mod common;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use http_body_util::BodyExt;
use tower::ServiceExt;
use uuid::Uuid;

#[tokio::test]
async fn test_health() {
    let app = common::app().await;

    let request = Request::builder()
        .method("GET")
        .uri("/health")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();

    assert_eq!(body, "Task API is running!");
}

#[tokio::test]
async fn create_task_returns_created_task() {
    let app = common::app().await;

    let request = Request::builder()
        .method("POST")
        .uri("/tasks")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"title":"Learn integration testing"}"#))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let task: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(task["title"], "Learn integration testing");
    assert_eq!(task["completed"], false);
    assert!(task["id"].is_string());
}

#[tokio::test]
async fn create_task_rejects_empty_title() {
    let app = common::app().await;

    let request = Request::builder()
        .method("POST")
        .uri("/tasks")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"title":"     "}"#))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

fn unique_email() -> String {
    format!("{}@example.com", Uuid::new_v4())
}

fn registration_request(email: &str, password: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "email": email,
                "password": password
            })
            .to_string(),
        ))
        .unwrap()
}

async fn register(app: Router, email: &str, password: &str) -> Response {
    app.oneshot(registration_request(email, password))
        .await
        .unwrap()
}

#[tokio::test]
async fn register_creates_user() {
    let pool = common::db().await;
    let app = task_api::build_app(pool.clone());

    let email = unique_email();
    let password = "correct horse battery staple";

    let response = register(app, &email, password).await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body = response.into_body().collect().await.unwrap().to_bytes();

    let user: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(user["email"], email);
    assert!(user["id"].is_string());
    assert!(user["created_at"].is_string());
    assert!(user["updated_at"].is_string());

    // Password hash must never appear in the API response
    assert!(user.get("password_hash").is_none());

    // Verify what was actually stored in PostgreSQL
    let stored_hash: String =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE email = $1")
            .bind(&email)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_ne!(stored_hash, password);

    assert!(task_api::auth::password::verify_password(password, &stored_hash).is_ok());
}

#[tokio::test]
async fn register_rejects_duplicate_email() {
    let email = unique_email();
    let pool = common::db().await;

    let first = register(
        task_api::build_app(pool.clone()),
        &email,
        "correct horse battery staple",
    )
    .await;

    assert_eq!(first.status(), StatusCode::CREATED);

    let second = register(
        task_api::build_app(pool),
        &email,
        "another correct horse battery staple",
    )
    .await;

    assert_eq!(second.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn register_rejects_invalid_email() {
    let response = register(
        common::app().await,
        "not-an-email",
        "correct horse battery staple",
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn register_rejects_short_password() {
    let response = register(common::app().await, "valid@example.com", "short").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
