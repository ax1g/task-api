use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

pub fn hash_password(plain_password: &str) -> Result<String, argon2::password_hash::Error> {
    let hash = Argon2::default().hash_password(plain_password.as_bytes())?;
    Ok(hash.to_string())
}

pub fn verify_password(
    plain_password: &str,
    encoded_hash: &str,
) -> Result<(), argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(encoded_hash)?;

    Argon2::default().verify_password(plain_password.as_bytes(), &parsed_hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verify_password() {
        let plain_password = "staple-horses-battery-3432";

        let hash = hash_password(plain_password).unwrap();

        assert!(hash.starts_with("$argon2id$"));

        assert!(verify_password(plain_password, &hash).is_ok());

        assert!(verify_password("wrong-fucin-pw", &hash).is_err());
    }

    #[test]
    fn same_password_produces_different_hashes() {
        let password = "same-password";

        let first = hash_password(password).unwrap();
        let second = hash_password(password).unwrap();

        println!("{first}");
        println!("{second}");
        assert_ne!(first, second);
    }
}
