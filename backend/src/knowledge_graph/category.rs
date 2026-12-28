use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    privacy::{fingerprint::fingerprint_category, private::Private},
};

const MAXIMUM_CATEGORY_LEVELS: usize = 6;
const PATH_SEPARATORS: [char; 2] = ['>', '›'];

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
    let mut categories = sqlx::query_as!(
        Category,
        r#"
        SELECT
            id AS "id: CategoryId",
            parent_category_id AS "parent_category_id: CategoryId",
            name AS "name: Private<String>"
        FROM categories
        WHERE user_id = $1
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?;
    categories.sort_by(|first, second| first.name.cmp(&second.name));
    Ok(categories)
}

pub async fn find_category_paths(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<String>> {
    let categories = find_categories(database, user_id).await?;
    let mut paths: Vec<String> = categories
        .iter()
        .map(|category| describe_path(category, &categories))
        .collect();
    paths.sort();
    Ok(paths)
}

pub fn describe_path(category: &Category, categories: &[Category]) -> String {
    let parent = categories
        .iter()
        .find(|parent| Some(parent.id) == category.parent_category_id);
    match parent {
        Some(parent) => format!("{} > {}", describe_path(parent, categories), category.name),
        None => category.name.clone(),
    }
}

pub async fn find_or_insert_category_path(
    database: &mut PgConnection,
    user_id: UserId,
    category_path: &str,
) -> sqlx::Result<Option<CategoryId>> {
    let mut deepest_category_id = None;
    for name in split_into_names(category_path) {
        let category_id =
            find_or_insert_category(&mut *database, user_id, deepest_category_id, name).await?;
        deepest_category_id = Some(category_id);
    }
    Ok(deepest_category_id)
}

fn split_into_names(category_path: &str) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for name in category_path.split(PATH_SEPARATORS) {
        let name = name.trim();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(MAXIMUM_CATEGORY_LEVELS);
    names
}

async fn find_or_insert_category(
    database: &mut PgConnection,
    user_id: UserId,
    parent_category_id: Option<CategoryId>,
    name: &str,
) -> sqlx::Result<CategoryId> {
    sqlx::query_scalar!(
        r#"
        INSERT INTO categories (id, user_id, parent_category_id, name, fingerprint)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id, parent_category_id, fingerprint)
        DO UPDATE SET name = categories.name
        RETURNING id AS "id: CategoryId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        parent_category_id.map(|id| id.0),
        Private(name) as _,
        fingerprint_category(name)?,
    )
    .fetch_one(database)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_paths_are_split_into_names() {
        assert_eq!(
            split_into_names("Science > Physics"),
            ["Science", "Physics"]
        );
        assert_eq!(split_into_names(" Science ›› Science"), ["Science"]);
        assert!(split_into_names(" ").is_empty());
    }
}
