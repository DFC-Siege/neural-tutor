use anyhow::{Context, anyhow, ensure};
use argon2::Argon2;
use tokio::task::spawn_blocking;

use super::content_key::{ContentKey, calculate_code};
use crate::{
    accounts::{credentials::Password, user::UserId},
    server::encryption::EncryptionKey,
};

const SALT_LENGTH: usize = 16;

pub fn lock_with_secret(key: &ContentKey, secret: &str) -> anyhow::Result<Vec<u8>> {
    lock(key, derive_from_secret(secret)?)
}

pub fn unlock_with_secret(
    locked_key: &[u8],
    owner: UserId,
    secret: &str,
) -> anyhow::Result<ContentKey> {
    unlock(locked_key, owner, derive_from_secret(secret)?)
}

pub async fn lock_with_password(key: ContentKey, password: Password) -> anyhow::Result<Vec<u8>> {
    spawn_blocking(move || {
        let salt = rand::random::<[u8; SALT_LENGTH]>();
        let locked_key = lock(&key, derive_from_password(&password, &salt)?)?;
        Ok([salt.as_slice(), &locked_key].concat())
    })
    .await?
}

pub async fn unlock_with_password(
    locked_key: Vec<u8>,
    owner: UserId,
    password: Password,
) -> anyhow::Result<ContentKey> {
    spawn_blocking(move || {
        ensure!(
            locked_key.len() > SALT_LENGTH,
            "the locked key is too short"
        );
        let (salt, locked_key) = locked_key.split_at(SALT_LENGTH);
        unlock(locked_key, owner, derive_from_password(&password, salt)?)
    })
    .await?
}

fn lock(key: &ContentKey, lock: EncryptionKey) -> anyhow::Result<Vec<u8>> {
    lock.encrypt(key.as_bytes(), key.owner.0.as_bytes())
}

fn unlock(locked_key: &[u8], owner: UserId, lock: EncryptionKey) -> anyhow::Result<ContentKey> {
    let bytes = lock.decrypt(locked_key, owner.0.as_bytes())?;
    let bytes = bytes.try_into().ok().context("the key is damaged")?;
    Ok(ContentKey::from_bytes(owner, bytes))
}

fn derive_from_secret(secret: &str) -> anyhow::Result<EncryptionKey> {
    calculate_code(secret.as_bytes(), b"content key").map(EncryptionKey::from_bytes)
}

fn derive_from_password(password: &Password, salt: &[u8]) -> anyhow::Result<EncryptionKey> {
    let mut bytes = [0; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut bytes)
        .map_err(|error| anyhow!("could not derive a key: {error}"))?;
    Ok(EncryptionKey::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn a_key_only_opens_with_what_locked_it() {
        let owner = UserId(Uuid::now_v7());
        let key = ContentKey::generate(owner);
        let password = |text: &str| Password::parse(text.to_owned()).unwrap();

        let locked = lock_with_password(key.clone(), password("a long password"))
            .await
            .unwrap();
        let opened = unlock_with_password(locked.clone(), owner, password("a long password"));
        assert_eq!(opened.await.unwrap().as_bytes(), key.as_bytes());
        let refused = unlock_with_password(locked, owner, password("another password"));
        assert!(refused.await.is_err());

        let locked = lock_with_secret(&key, "token").unwrap();
        assert!(unlock_with_secret(&locked, owner, "token").is_ok());
        assert!(unlock_with_secret(&locked, owner, "other").is_err());
        assert!(unlock_with_secret(&locked, UserId(Uuid::now_v7()), "token").is_err());
    }
}
