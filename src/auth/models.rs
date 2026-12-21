use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email)]
    #[validate(length(max = 254))]
    pub email: String,

    #[validate(length(min = 15, max = 128))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    #[validate(length(max = 254))]
    pub email: String,

    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(crate) struct UserCredentials {
    pub(crate) id: Uuid,
    pub(crate) password_hash: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_registration() {
        let request = RegisterRequest {
            email: "ag@example.com".to_owned(),
            password: "horse battery chat youtube".to_owned(),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn rejects_invalid_email() {
        let request = RegisterRequest {
            email: "not-an-email".to_owned(),
            password: "horse battery chat youtube".to_owned(),
        };

        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_short_password() {
        let request = RegisterRequest {
            email: "not-an-email".to_owned(),
            password: "short".to_owned(),
        };

        assert!(request.validate().is_err());
    }
}
