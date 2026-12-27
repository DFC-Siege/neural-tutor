mod fingerprints;
mod tables;

use sqlx::{AssertSqlSafe, PgConnection, PgPool, Row};
use tracing::warn;
use uuid::Uuid;

use self::{
    fingerprints::insert_fingerprints,
    tables::{PRIVATE_TABLES, PrivateTable},
};
use super::content_key::encrypt;
use crate::accounts::user::UserId;

const ROWS_AT_ONCE: usize = 50;

pub enum FirstEncryption {
    ContentEncrypted,
    NothingToEncrypt,
}

pub async fn encrypt_existing_content(
    database: &mut PgConnection,
    user_id: UserId,
) -> anyhow::Result<FirstEncryption> {
    let mut encrypted_row_count = 0;
    for table in &PRIVATE_TABLES {
        encrypted_row_count += encrypt_table(database, user_id, table).await?;
    }
    insert_fingerprints(database, user_id).await?;
    Ok(match encrypted_row_count {
        0 => FirstEncryption::NothingToEncrypt,
        _ => FirstEncryption::ContentEncrypted,
    })
}

pub async fn remove_readable_remains(database: PgPool) {
    for PrivateTable { name, .. } in &PRIVATE_TABLES {
        let command = AssertSqlSafe(format!("VACUUM (FULL, ANALYZE) {name}"));
        if let Err(error) = sqlx::raw_sql(command).execute(&database).await {
            warn!(%error, name, "could not clean up a table after encrypting it");
        }
    }
}

async fn encrypt_table(
    database: &mut PgConnection,
    user_id: UserId,
    table: &PrivateTable,
) -> anyhow::Result<usize> {
    let PrivateTable {
        name,
        key,
        owner_condition,
        columns,
    } = table;
    let find_ids = format!("SELECT {key} FROM {name} WHERE {owner_condition}");
    let ids: Vec<Uuid> = sqlx::query_scalar(AssertSqlSafe(find_ids))
        .bind(user_id.0)
        .fetch_all(&mut *database)
        .await?;
    let find_rows = format!(
        "SELECT {key}, {} FROM {name} WHERE {key} = ANY($1)",
        columns.join(", "),
    );
    let assignments: Vec<String> = columns
        .iter()
        .zip(2..)
        .map(|(column, position)| format!("{column} = ${position}"))
        .collect();
    let update_row = format!(
        "UPDATE {name} SET {} WHERE {key} = $1",
        assignments.join(", "),
    );
    for some_ids in ids.chunks(ROWS_AT_ONCE) {
        let rows = sqlx::query(AssertSqlSafe(find_rows.clone()))
            .bind(some_ids)
            .fetch_all(&mut *database)
            .await?;
        for row in rows {
            let mut update =
                sqlx::query(AssertSqlSafe(update_row.clone())).bind(row.try_get::<Uuid, _>(0)?);
            for position in 1..=columns.len() {
                let content: Option<Vec<u8>> = row.try_get(position)?;
                update = update.bind(content.map(|content| encrypt(&content)).transpose()?);
            }
            update.execute(&mut *database).await?;
        }
    }
    Ok(ids.len())
}
