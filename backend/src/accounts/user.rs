use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use super::{
    appearance::Appearance, cloud_settings::CloudSettings, credentials::EmailAddress,
    language::Language, password::PasswordHash,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserId(pub Uuid);

#[derive(Serialize)]
pub struct User {
    pub id: UserId,
    pub email: String,
    pub language: Option<Language>,
    pub appearance: Option<Json<Appearance>>,
    pub cloud_settings: Option<Json<CloudSettings>>,
    #[serde(rename = "has_saved_recovery_code")]
    pub recovery_code_is_saved: bool,
}

pub struct UserWithPassword {
    pub user: User,
    pub password_hash: PasswordHash,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PasswordOrigin {
    ChosenByUser,
    GivenByAdministrator,
}

pub enum UserInsertion {
    Inserted(User),
    EmailAlreadyRegistered,
}

pub async fn insert_user(
    database: &PgPool,
    email: &EmailAddress,
    password_hash: &PasswordHash,
    password_origin: PasswordOrigin,
) -> sqlx::Result<UserInsertion> {
    let inserted_user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (id, email, password_hash, password_is_temporary)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT DO NOTHING
        RETURNING id AS "id: UserId", email, language AS "language: Language",
            appearance AS "appearance: Json<Appearance>",
            cloud_settings AS "cloud_settings: Json<CloudSettings>", recovery_code_is_saved
        "#,
        Uuid::now_v7(),
        email.as_str(),
        password_hash.as_str(),
        password_origin == PasswordOrigin::GivenByAdministrator,
    )
    .fetch_optional(database)
    .await?;

    Ok(match inserted_user {
        Some(user) => UserInsertion::Inserted(user),
        None => UserInsertion::EmailAlreadyRegistered,
    })
}

pub async fn find_user_by_id(database: &PgPool, user_id: UserId) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id AS "id: UserId", email, language AS "language: Language",
            appearance AS "appearance: Json<Appearance>",
            cloud_settings AS "cloud_settings: Json<CloudSettings>", recovery_code_is_saved
        FROM users
        WHERE id = $1
        "#,
        user_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_user_with_password_by_email(
    database: &PgPool,
    email: &EmailAddress,
) -> sqlx::Result<Option<UserWithPassword>> {
    let user_id = sqlx::query_scalar!(
        r#"SELECT id AS "id: UserId" FROM users WHERE lower(email) = lower($1)"#,
        email.as_str(),
    )
    .fetch_optional(database)
    .await?;
    match user_id {
        Some(user_id) => find_user_with_password_by_id(database, user_id).await,
        None => Ok(None),
    }
}

pub async fn find_user_with_password_by_id(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Option<UserWithPassword>> {
    let row = sqlx::query!(
        r#"
        SELECT id AS "id: UserId", email, language AS "language: Language",
            appearance AS "appearance: Json<Appearance>",
            cloud_settings AS "cloud_settings: Json<CloudSettings>", recovery_code_is_saved, password_hash
        FROM users
        WHERE id = $1
        "#,
        user_id.0,
    )
    .fetch_optional(database)
    .await?;

    Ok(row.map(|row| UserWithPassword {
        user: User {
            id: row.id,
            email: row.email,
            language: row.language,
            appearance: row.appearance,
            cloud_settings: row.cloud_settings,
            recovery_code_is_saved: row.recovery_code_is_saved,
        },
        password_hash: PasswordHash::from_stored_value(row.password_hash),
    }))
}
