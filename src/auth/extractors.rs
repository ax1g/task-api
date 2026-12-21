use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request},
};
use tower_sessions::Session;
use uuid::Uuid;

use crate::auth::session::USER_ID_KEY;

pub struct AuthenticatedUser {
    pub id: Uuid,
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let session = Session::from_request_parts(parts, state).await?;

        let user_id = session.get::<Uuid>(USER_ID_KEY).await.map_err(|err| {
            eprintln!("Failed to read authentication session: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to read session")
        })?;

        match user_id {
            Some(id) => Ok(Self { id }),
            None => Err((StatusCode::UNAUTHORIZED, "Authentication required")),
        }
    }
}
