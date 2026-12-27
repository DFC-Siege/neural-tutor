use sqlx::PgPool;

use super::{
    credentials::{Credentials, Password},
    password::{
        PasswordHash, PasswordVerification, simulate_password_verification, verify_password,
    },
    user::{User, UserId, find_user_with_password_by_email, find_user_with_password_by_id},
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

pub async fn find_verified_user(
    database: &PgPool,
    credentials: Credentials,
) -> ApplicationResult<User> {
    let (user, password_hash) = find_user_with_password_by_email(database, &credentials.email)
        .await?
        .map(|found| (found.user, found.password_hash))
        .unzip();
    require_correct_password(credentials.password, password_hash).await?;
    user.ok_or(ApplicationError::IncorrectCredentials)
}

pub async fn require_password_of_user(
    database: &PgPool,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<User> {
    let found = find_user_with_password_by_id(database, user_id)
        .await?
        .ok_or(ApplicationError::NotLoggedIn)?;
    match verify_password(password, found.password_hash).await? {
        PasswordVerification::Correct => Ok(found.user),
        PasswordVerification::Incorrect => {
            Err(ApplicationError::InvalidInput("The password is incorrect"))
        }
    }
}
