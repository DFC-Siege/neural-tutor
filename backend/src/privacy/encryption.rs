use anyhow::{anyhow, ensure};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};

const NONCE_LENGTH: usize = 24;

pub struct EncryptionKey([u8; 32]);

impl EncryptionKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn encrypt(&self, plaintext: &[u8], owner: &[u8]) -> anyhow::Result<Vec<u8>> {
        let nonce = rand::random::<[u8; NONCE_LENGTH]>();
        let payload = Payload {
            msg: plaintext,
            aad: owner,
        };
        let ciphertext = XChaCha20Poly1305::new(&self.0.into())
            .encrypt(&XNonce::from(nonce), payload)
            .map_err(|_| anyhow!("could not encrypt the value"))?;
        Ok([nonce.as_slice(), &ciphertext].concat())
    }

    pub fn decrypt(&self, encrypted: &[u8], owner: &[u8]) -> anyhow::Result<Vec<u8>> {
        ensure!(
            encrypted.len() > NONCE_LENGTH,
            "the encrypted value is too short"
        );
        let (nonce, ciphertext) = encrypted.split_at(NONCE_LENGTH);
        let nonce = <[u8; NONCE_LENGTH]>::try_from(nonce)?;
        let payload = Payload {
            msg: ciphertext,
            aad: owner,
        };
        XChaCha20Poly1305::new(&self.0.into())
            .decrypt(&XNonce::from(nonce), payload)
            .map_err(|_| anyhow!("could not decrypt the value"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_key() -> EncryptionKey {
        EncryptionKey::from_bytes([7; 32])
    }

    #[test]
    fn encrypted_value_can_be_decrypted_by_its_owner() {
        let encrypted = example_key().encrypt(b"secret", b"owner").unwrap();
        assert_eq!(
            example_key().decrypt(&encrypted, b"owner").unwrap(),
            b"secret"
        );
    }

    #[test]
    fn encrypted_value_cannot_be_decrypted_for_another_owner() {
        let encrypted = example_key().encrypt(b"secret", b"owner").unwrap();
        assert!(example_key().decrypt(&encrypted, b"other").is_err());
    }
}
