use super::{
    credentials::Password,
    password::{
        PasswordHash, PasswordVerification, simulate_password_verification, verify_password,
    },
};
use crate::server::application_error::{ApplicationError, ApplicationResult};

pub async fn require_correct_password(
    password: Password,
    stored_hash: Option<PasswordHash>,
) -> ApplicationResult<()> {
    let Some(stored_hash) = stored_hash else {
        simulate_password_verification(password).await?;
        return Err(ApplicationError::IncorrectCredentials);
    };
    match verify_password(password, stored_hash).await? {
        PasswordVerification::Correct => Ok(()),
        PasswordVerification::Incorrect => Err(ApplicationError::IncorrectCredentials),
    }
}
