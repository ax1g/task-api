mod db;

use std::env;

use task_api::{auth::session, build_app};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")?;
    let pool = db::connect(&database_url).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let session_store = session::create_store(pool.clone()).await?;

    let secure_cookie = env::var("SESSION_COOKIE_SECURE")
        .unwrap_or_else(|_| "true".to_owned())
        .parse::<bool>()?;

    println!("Database connected and migrations applied!");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, build_app(pool, session_store, secure_cookie)).await?;

    Ok(())
}
