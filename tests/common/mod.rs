use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::env;
use task_api::build_app;

pub async fn app() -> Router {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");

    let database_name = database_url
        .split('?')
        .next()
        .and_then(|url| url.rsplit('/').next());

    assert_eq!(
        database_name,
        Some("task_api_test"),
        "Refusing to run integration tests against a non-test database"
    );

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    build_app(pool)
}
