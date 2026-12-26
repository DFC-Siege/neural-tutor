use std::sync::LazyLock;

use anyhow::anyhow;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc},
};
use tokio::task::spawn_blocking;

use super::credentials::Password;

static HASH_FOR_UNKNOWN_USERS: LazyLock<PasswordHash> = LazyLock::new(|| {
    calculate_password_hash(b"password of a user that does not exist")
        .expect("hashing a constant password should succeed")
});

#[derive(Clone)]
pub struct PasswordHash(String);

#[derive(Debug, PartialEq, Eq)]
pub enum PasswordVerification {
    Correct,
    Incorrect,
}

impl PasswordHash {
    pub fn from_stored_value(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub async fn hash_password(password: Password) -> anyhow::Result<PasswordHash> {
    spawn_blocking(move || calculate_password_hash(password.as_bytes())).await?
}

pub async fn verify_password(
    password: Password,
    password_hash: PasswordHash,
) -> anyhow::Result<PasswordVerification> {
    spawn_blocking(move || compare_password(&password, &password_hash)).await?
}

pub async fn simulate_password_verification(password: Password) -> anyhow::Result<()> {
    spawn_blocking(move || compare_password(&password, &HASH_FOR_UNKNOWN_USERS)).await??;
    Ok(())
}

fn calculate_password_hash(password: &[u8]) -> anyhow::Result<PasswordHash> {
    Argon2::default()
        .hash_password(password)
        .map(|hash| PasswordHash(hash.to_string()))
        .map_err(|error| anyhow!("could not hash the password: {error}"))
}

fn compare_password(
    password: &Password,
    password_hash: &PasswordHash,
) -> anyhow::Result<PasswordVerification> {
    let parsed_hash = phc::PasswordHash::new(password_hash.as_str())
        .map_err(|error| anyhow!("the stored password hash is invalid: {error}"))?;
    let verification = Argon2::default().verify_password(password.as_bytes(), &parsed_hash);
    Ok(match verification {
        Ok(()) => PasswordVerification::Correct,
        Err(_) => PasswordVerification::Incorrect,
    })
}
