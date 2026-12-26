use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::accounts::user::UserId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct CategoryId(pub Uuid);

#[derive(Serialize)]
pub struct Category {
    pub id: CategoryId,
    pub parent_category_id: Option<CategoryId>,
    pub name: String,
}

pub async fn find_categories(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<Category>> {
    sqlx::query_as!(
        Category,
        r#"
        SELECT
            id AS "id: CategoryId",
            parent_category_id AS "parent_category_id: CategoryId",
            name
        FROM categories
        WHERE user_id = $1
        ORDER BY name
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_category_paths(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"
        WITH RECURSIVE category_paths AS (
            SELECT id, name AS path
            FROM categories
            WHERE user_id = $1 AND parent_category_id IS NULL
            UNION ALL
            SELECT categories.id, category_paths.path || ' > ' || categories.name
            FROM categories
            JOIN category_paths ON categories.parent_category_id = category_paths.id
        )
        SELECT path AS "path!" FROM category_paths ORDER BY path
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_or_insert_category_path(
    database: &mut PgConnection,
    user_id: UserId,
    category_path: &[String],
) -> sqlx::Result<Option<CategoryId>> {
    let mut deepest_category_id = None;
    for name in category_path {
        let category_id =
            find_or_insert_category(&mut *database, user_id, deepest_category_id, name).await?;
        deepest_category_id = Some(category_id);
    }
    Ok(deepest_category_id)
}

async fn find_or_insert_category(
    database: &mut PgConnection,
    user_id: UserId,
    parent_category_id: Option<CategoryId>,
    name: &str,
) -> sqlx::Result<CategoryId> {
    sqlx::query_scalar!(
        r#"
        INSERT INTO categories (id, user_id, parent_category_id, name)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (user_id, parent_category_id, lower(name))
        DO UPDATE SET name = categories.name
        RETURNING id AS "id: CategoryId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        parent_category_id.map(|id| id.0),
        name,
    )
    .fetch_one(database)
    .await
}
