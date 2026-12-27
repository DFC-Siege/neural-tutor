use sqlx::{PgConnection, PgPool};

use super::{
    content_access::{
        ContentLock, OpenedContent, create_key, find_content_lock, lock_existing_content,
    },
    credentials::Password,
    password::hash_password,
    user::UserId,
};
use crate::server::application_error::{ApplicationError, ApplicationResult};

pub async fn choose_first_password(
    database: &PgPool,
    user_id: UserId,
    new_password: Password,
) -> ApplicationResult<OpenedContent> {
    let mut transaction = database.begin().await?;
    let ContentLock::NotLockedYet { .. } = find_content_lock(&mut transaction, user_id).await?
    else {
        return Err(ApplicationError::IncorrectCredentials);
    };
    save_own_password(&mut transaction, user_id, new_password.clone()).await?;
    let content = lock_existing_content(&mut transaction, user_id, new_password).await?;
    transaction.commit().await?;
    Ok(content.finish(database))
}

pub async fn start_without_content(
    database: &PgPool,
    user_id: UserId,
    new_password: Password,
) -> ApplicationResult<OpenedContent> {
    let mut transaction = database.begin().await?;
    let ContentLock::ByRecoveryCodeOnly = find_content_lock(&mut transaction, user_id).await?
    else {
        return Err(ApplicationError::IncorrectCredentials);
    };
    delete_content(&mut transaction, user_id).await?;
    save_own_password(&mut transaction, user_id, new_password.clone()).await?;
    let opened_content = create_key(&mut transaction, user_id, new_password).await?;
    transaction.commit().await?;
    Ok(opened_content)
}

async fn save_own_password(
    database: &mut PgConnection,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<()> {
    let password_hash = hash_password(password).await?;
    sqlx::query!(
        "UPDATE users SET password_hash = $2, password_is_temporary = false WHERE id = $1",
        user_id.0,
        password_hash.as_str(),
    )
    .execute(database)
    .await?;
    Ok(())
}

async fn delete_content(database: &mut PgConnection, user_id: UserId) -> sqlx::Result<()> {
    for command in [
        "DELETE FROM subjects WHERE user_id = $1",
        "DELETE FROM categories WHERE user_id = $1",
        "DELETE FROM sources WHERE user_id = $1",
        "DELETE FROM custom_tools WHERE user_id = $1",
        "DELETE FROM tutor_instructions WHERE user_id = $1",
        "DELETE FROM language_model_connections WHERE user_id = $1",
        "DELETE FROM sessions WHERE user_id = $1",
        "DELETE FROM access_tokens WHERE user_id = $1",
    ] {
        sqlx::query(command)
            .bind(user_id.0)
            .execute(&mut *database)
            .await?;
    }
    Ok(())
}
