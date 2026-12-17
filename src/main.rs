mod db;

use std::env;
use task_api::build_app;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")?;
    let pool = db::connect(&database_url).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    println!("Database connected and migrations applied!");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, build_app(pool)).await?;

    Ok(())
}
