use anyhow::{Context, anyhow};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::encryption::EncryptionKey;
use crate::accounts::user::UserId;

tokio::task_local! {
    static CURRENT_KEY: ContentKey;
}

#[derive(Clone)]
pub struct ContentKey {
    pub owner: UserId,
    bytes: [u8; 32],
}

impl ContentKey {
    pub fn generate(owner: UserId) -> Self {
        Self::from_bytes(owner, rand::random())
    }

    pub fn from_bytes(owner: UserId, bytes: [u8; 32]) -> Self {
        Self { owner, bytes }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub async fn while_unlocked<Work: Future>(self, work: Work) -> Work::Output {
        CURRENT_KEY.scope(self, work).await
    }
}

pub fn encrypt(content: &[u8]) -> anyhow::Result<Vec<u8>> {
    with_current_key(|key| {
        EncryptionKey::from_bytes(key.bytes).encrypt(content, key.owner.0.as_bytes())
    })
}

pub fn decrypt(encrypted: &[u8]) -> anyhow::Result<Vec<u8>> {
    with_current_key(|key| {
        EncryptionKey::from_bytes(key.bytes).decrypt(encrypted, key.owner.0.as_bytes())
    })
}

pub fn calculate_keyed_code(purpose: &[u8], message: &[u8]) -> anyhow::Result<[u8; 32]> {
    with_current_key(|key| calculate_code(&calculate_code(&key.bytes, purpose)?, message))
}

pub fn calculate_code(key: &[u8], message: &[u8]) -> anyhow::Result<[u8; 32]> {
    let mut code = Hmac::<Sha256>::new_from_slice(key).map_err(|error| anyhow!(error))?;
    code.update(message);
    Ok(code.finalize().into_bytes().into())
}

fn with_current_key<Output>(
    action: impl FnOnce(&ContentKey) -> anyhow::Result<Output>,
) -> anyhow::Result<Output> {
    CURRENT_KEY
        .try_with(action)
        .context("the content is locked")?
}
