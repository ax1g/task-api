use axum::Router;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;
use task_api::{auth::session, build_app};

pub async fn db() -> PgPool {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");

    assert!(
        database_url
            .split('?')
            .next()
            .and_then(|url| url.rsplit('/').next())
            == Some("task_api_test"),
        "Refusing to run tests against a non-test database"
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

    pool
}

pub async fn app_with_db() -> (Router, PgPool) {
    let pool = db().await;

    let session_store = session::create_store(pool.clone())
        .await
        .expect("Failed to initialize test session store");

    let app = build_app(pool.clone(), session_store, false);

    (app, pool)
}

pub async fn app() -> Router {
    app_with_db().await.0
}
