use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::env;
use task_api::build_app;

pub async fn app() -> Router {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .unwrap();

    sqlx::migrate!("./migrations").run(&pool).await.unwrap();

    build_app(pool)
}
