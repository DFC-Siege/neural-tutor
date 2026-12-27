use anyhow::Context;
use sqlx::{PgConnection, PgPool};

use super::{credentials::Password, password::hash_password, user::UserId};
use crate::{
    privacy::{
        content_key::ContentKey,
        first_encryption::{FirstEncryption, encrypt_existing_content, remove_readable_remains},
        locked_key::{
            lock_with_password, lock_with_secret, unlock_with_password, unlock_with_secret,
        },
        recovery_code::RecoveryCode,
    },
    server::application_error::{ApplicationError, ApplicationResult},
};

pub struct OpenedContent {
    pub key: ContentKey,
    pub new_recovery_code: Option<RecoveryCode>,
}

pub struct NewlyLockedContent {
    opened_content: OpenedContent,
    first_encryption: FirstEncryption,
}

impl NewlyLockedContent {
    pub fn finish(self, database: &PgPool) -> OpenedContent {
        if let FirstEncryption::ContentEncrypted = self.first_encryption {
            tokio::spawn(remove_readable_remains(database.clone()));
        }
        self.opened_content
    }
}

pub enum ContentLock {
    NotLockedYet { password_is_temporary: bool },
    ByPassword(Vec<u8>),
    ByRecoveryCodeOnly,
}

pub async fn open_content(
    database: &PgPool,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<OpenedContent> {
    let content_lock = find_content_lock(&mut *database.acquire().await?, user_id).await?;
    match content_lock {
        ContentLock::NotLockedYet { .. } => {
            lock_content_with_own_password(database, user_id, password).await
        }
        ContentLock::ByPassword(locked_key) => Ok(OpenedContent {
            key: unlock_with_password(locked_key, user_id, password).await?,
            new_recovery_code: None,
        }),
        ContentLock::ByRecoveryCodeOnly => Err(ApplicationError::ContentLocked),
    }
}

pub async fn recover_content(
    database: &PgPool,
    user_id: UserId,
    code: &RecoveryCode,
    new_password: Password,
) -> ApplicationResult<ContentKey> {
    let locked_key = sqlx::query_scalar!(
        "SELECT content_key_by_recovery_code FROM users WHERE id = $1",
        user_id.0,
    )
    .fetch_one(database)
    .await?;
    let key = locked_key
        .and_then(|locked_key| unlock_with_secret(&locked_key, user_id, code.as_str()).ok())
        .ok_or(ApplicationError::IncorrectRecoveryCode)?;
    replace_password(database, key.clone(), new_password).await?;
    mark_recovery_code_saved(database, user_id).await?;
    Ok(key)
}

pub async fn replace_password(
    database: &PgPool,
    key: ContentKey,
    new_password: Password,
) -> ApplicationResult<()> {
    let user_id = key.owner;
    let locked_key = lock_with_password(key, new_password.clone()).await?;
    let password_hash = hash_password(new_password).await?;
    let mut transaction = database.begin().await?;
    sqlx::query!(
        r#"
        UPDATE users
        SET password_hash = $2, content_key_by_password = $3, password_is_temporary = false
        WHERE id = $1
        "#,
        user_id.0,
        password_hash.as_str(),
        locked_key,
    )
    .execute(&mut *transaction)
    .await?;
    sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user_id.0)
        .execute(&mut *transaction)
        .await?;
    sqlx::query!("DELETE FROM access_tokens WHERE user_id = $1", user_id.0)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn renew_recovery_code(
    database: &PgPool,
    key: &ContentKey,
) -> ApplicationResult<RecoveryCode> {
    let code = RecoveryCode::generate();
    sqlx::query!(
        r#"
        UPDATE users
        SET content_key_by_recovery_code = $2, recovery_code_is_saved = false
        WHERE id = $1
        "#,
        key.owner.0,
        lock_with_secret(key, code.as_str())?,
    )
    .execute(database)
    .await?;
    Ok(code)
}

pub async fn mark_recovery_code_saved(database: &PgPool, user_id: UserId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET recovery_code_is_saved = true WHERE id = $1",
        user_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_content_lock(
    database: &mut PgConnection,
    user_id: UserId,
) -> sqlx::Result<ContentLock> {
    let user = sqlx::query!(
        r#"
        SELECT
            content_key_by_password,
            content_key_by_recovery_code IS NOT NULL AS "has_code!",
            password_is_temporary
        FROM users
        WHERE id = $1
        FOR NO KEY UPDATE
        "#,
        user_id.0,
    )
    .fetch_one(database)
    .await?;
    Ok(match (user.content_key_by_password, user.has_code) {
        (Some(locked_key), _) => ContentLock::ByPassword(locked_key),
        (None, true) => ContentLock::ByRecoveryCodeOnly,
        (None, false) => ContentLock::NotLockedYet {
            password_is_temporary: user.password_is_temporary,
        },
    })
}

async fn lock_content_with_own_password(
    database: &PgPool,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<OpenedContent> {
    let mut transaction = database.begin().await?;
    match find_content_lock(&mut transaction, user_id).await? {
        ContentLock::NotLockedYet {
            password_is_temporary: false,
        } => {}
        ContentLock::NotLockedYet {
            password_is_temporary: true,
        } => return Err(ApplicationError::PasswordIsTemporary),
        ContentLock::ByPassword(_) | ContentLock::ByRecoveryCodeOnly => {
            return Err(ApplicationError::InvalidInput(
                "Your content was just encrypted in another window. Log in again",
            ));
        }
    }
    let content = lock_existing_content(&mut transaction, user_id, password).await?;
    transaction.commit().await?;
    Ok(content.finish(database))
}

pub async fn lock_existing_content(
    database: &mut PgConnection,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<NewlyLockedContent> {
    let opened_content = create_key(database, user_id, password).await?;
    let first_encryption = opened_content
        .key
        .clone()
        .while_unlocked(encrypt_existing_content(database, user_id))
        .await
        .context("could not encrypt the existing content")?;
    Ok(NewlyLockedContent {
        opened_content,
        first_encryption,
    })
}

pub async fn create_key(
    database: &mut PgConnection,
    user_id: UserId,
    password: Password,
) -> ApplicationResult<OpenedContent> {
    let key = ContentKey::generate(user_id);
    let code = RecoveryCode::generate();
    sqlx::query!(
        r#"
        UPDATE users
        SET
            content_key_by_password = $2,
            content_key_by_recovery_code = $3,
            recovery_code_is_saved = false
        WHERE id = $1
        "#,
        user_id.0,
        lock_with_password(key.clone(), password).await?,
        lock_with_secret(&key, code.as_str())?,
    )
    .execute(database)
    .await?;
    Ok(OpenedContent {
        key,
        new_recovery_code: Some(code),
    })
}
