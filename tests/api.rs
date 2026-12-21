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
    let (app, pool) = common::app_with_db().await;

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
    let first = register(common::app().await, &email, "correct horse battery staple").await;

    assert_eq!(first.status(), StatusCode::CREATED);

    let second = register(
        common::app().await,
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

fn login_request(email: &str, password: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/auth/login")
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

#[tokio::test]
async fn login_creates_authenticated_session() {
    let app = common::app().await;
    let email = format!("{}@example.com", uuid::Uuid::new_v4());
    let password = "correct horse battery staple";

    let registration = app
        .clone()
        .oneshot(registration_request(&email, password))
        .await
        .unwrap();

    assert_eq!(registration.status(), StatusCode::CREATED);

    let response = app.oneshot(login_request(&email, password)).await.unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let cookie = response
        .headers()
        .get(axum::http::header::SET_COOKIE)
        .expect("Login should issue a session cookie")
        .to_str()
        .unwrap();

    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Lax"));
}

#[tokio::test]
async fn login_rejects_incorrect_password() {
    let app = common::app().await;
    let email = format!("{}@example.com", uuid::Uuid::new_v4());

    let registration = app
        .clone()
        .oneshot(registration_request(&email, "correct horse battery staple"))
        .await
        .unwrap();

    assert_eq!(registration.status(), StatusCode::CREATED);

    let response = app
        .oneshot(login_request(&email, "incorrect password"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn login_rejects_unknown_email() {
    let email = format!("{}@example.com", uuid::Uuid::new_v4());

    let response = common::app()
        .await
        .oneshot(login_request(&email, "correct horse battery staple"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

async fn register_and_login(app: &Router) -> String {
    let email = format!("{}@example.com", uuid::Uuid::new_v4());
    let password = "correct horse battery staple";

    let registration = app
        .clone()
        .oneshot(registration_request(&email, password))
        .await
        .unwrap();

    assert_eq!(registration.status(), StatusCode::CREATED);

    let login = app
        .clone()
        .oneshot(login_request(&email, password))
        .await
        .unwrap();

    assert_eq!(login.status(), StatusCode::NO_CONTENT);

    login
        .headers()
        .get(axum::http::header::SET_COOKIE)
        .expect("Expected session cookie")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

fn cookie_request(method: &str, uri: &str, cookie: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(axum::http::header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn me_rejects_unauthenticated_requests() {
    let app = common::app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_returns_authenticated_user() {
    let app = common::app().await;
    let cookie = register_and_login(&app).await;

    let response = app
        .oneshot(cookie_request("GET", "/auth/me", &cookie))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();

    let user: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(user["id"].is_string());
    assert!(user["email"].is_string());
    assert!(user.get("password_hash").is_none());
}

#[tokio::test]
async fn logout_invalidates_session() {
    let app = common::app().await;
    let cookie = register_and_login(&app).await;

    let logout_response = app
        .clone()
        .oneshot(cookie_request("POST", "/auth/logout", &cookie))
        .await
        .unwrap();

    assert_eq!(logout_response.status(), StatusCode::NO_CONTENT);

    // Reuse the exact same cookie.
    let me_response = app
        .oneshot(cookie_request("GET", "/auth/me", &cookie))
        .await
        .unwrap();

    assert_eq!(me_response.status(), StatusCode::UNAUTHORIZED);
}
