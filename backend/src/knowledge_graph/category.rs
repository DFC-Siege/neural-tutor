use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    privacy::{content_key::calculate_fingerprint, private::Private},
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

pub fn fingerprint_category(name: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("category", name)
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

fn describe_path(category: &Category, categories: &[Category]) -> String {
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
    category_path: &[String],
) -> sqlx::Result<Option<CategoryId>> {
    let mut deepest_category_id = None;
    for name in split_into_names(category_path) {
        let category_id =
            find_or_insert_category(&mut *database, user_id, deepest_category_id, name).await?;
        deepest_category_id = Some(category_id);
    }
    Ok(deepest_category_id)
}

fn split_into_names(category_path: &[String]) -> Vec<&str> {
    let relevant_path = match category_path {
        [first, .., last] if starts_with_name(last, first) => std::slice::from_ref(last),
        _ => category_path,
    };
    let mut names: Vec<&str> = Vec::new();
    for name in relevant_path
        .iter()
        .flat_map(|name| name.split(PATH_SEPARATORS))
    {
        let name = name.trim();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(MAXIMUM_CATEGORY_LEVELS);
    names
}

fn starts_with_name(path: &str, name: &str) -> bool {
    let first_name = path.split(PATH_SEPARATORS).next().unwrap_or_default();
    first_name.trim().eq_ignore_ascii_case(name.trim())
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
    fn categories_written_as_paths_are_split() {
        for (written, expected) in [
            (vec!["Science", "Physics"], vec!["Science", "Physics"]),
            (
                vec![
                    "Science",
                    "Science > Physics",
                    "Science > Chemistry > Metals",
                ],
                vec!["Science", "Chemistry", "Metals"],
            ),
            (
                vec!["Science > Physics", "Quantum mechanics"],
                vec!["Science", "Physics", "Quantum mechanics"],
            ),
            (
                vec!["Science", "Physics > Quantum mechanics"],
                vec!["Science", "Physics", "Quantum mechanics"],
            ),
            (vec![" "], vec![]),
        ] {
            let written: Vec<String> = written.into_iter().map(str::to_owned).collect();
            assert_eq!(split_into_names(&written), expected);
        }
    }
}
