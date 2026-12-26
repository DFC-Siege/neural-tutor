use reqwest::Response;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BodyError {
    #[error("the response is too large")]
    TooLarge,
    #[error(transparent)]
    Interrupted(#[from] reqwest::Error),
}

pub async fn read_limited_body(
    mut response: Response,
    maximum_bytes: usize,
) -> Result<Vec<u8>, BodyError> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if body.len() + chunk.len() > maximum_bytes {
            return Err(BodyError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}
