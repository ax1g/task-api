use sqlx::PgPool;
use time::Duration;
use tower_sessions::{Expiry, SessionManagerLayer, cookie::SameSite};
use tower_sessions_sqlx_store::PostgresStore;

pub(crate) const USER_ID_KEY: &str = "authenticated_user_id";

pub async fn create_store(pool: PgPool) -> Result<PostgresStore, sqlx::Error> {
    let store = PostgresStore::new(pool);

    store.migrate().await?;

    Ok(store)
}

pub fn layer(store: PostgresStore, secure_cookie: bool) -> SessionManagerLayer<PostgresStore> {
    SessionManagerLayer::new(store)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(secure_cookie)
        .with_expiry(Expiry::OnInactivity(Duration::hours(12)))
        .with_always_save(true)
}
