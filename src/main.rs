mod db;
mod handlers;
mod models;

use axum::{
    Router,
    routing::{get, post},
};

use std::env;

async fn health_check() -> &'static str {
    "Task API is running!"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")?;
    let pool = db::connect(&database_url).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    println!("Database connected and migrations applied!");

    let app = Router::new()
        .route("/health", get(health_check))
        .route(
            "/tasks",
            post(handlers::tasks::create_task).get(handlers::tasks::list_tasks),
        )
        .route(
            "/tasks/{id}",
            get(handlers::tasks::get_task)
                .patch(handlers::tasks::update_task)
                .delete(handlers::tasks::delete_task),
        )
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await?;

    Ok(())
}
