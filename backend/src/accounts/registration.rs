use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "registration_policy", rename_all = "snake_case")]
pub enum RegistrationPolicy {
    Open,
    Closed,
}

pub async fn find_registration_policy(database: &PgPool) -> sqlx::Result<RegistrationPolicy> {
    sqlx::query_scalar!(
        r#"SELECT policy AS "policy: RegistrationPolicy" FROM registration_settings"#
    )
    .fetch_one(database)
    .await
}

pub async fn change_registration_policy(
    database: &PgPool,
    policy: RegistrationPolicy,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE registration_settings SET policy = $1",
        policy as RegistrationPolicy,
    )
    .execute(database)
    .await?;
    Ok(())
}
