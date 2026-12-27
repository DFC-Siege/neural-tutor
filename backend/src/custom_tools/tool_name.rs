use sqlx::PgConnection;

use super::custom_tool::CustomToolId;
use crate::{accounts::user::UserId, privacy::private::Private};

pub async fn pick_free_name_of_user(
    database: &mut PgConnection,
    user_id: UserId,
    named_tool_id: CustomToolId,
    name: &str,
) -> sqlx::Result<String> {
    let taken_names = sqlx::query_scalar!(
        r#"
        SELECT name AS "name!: Private<String>"
        FROM custom_tools
        WHERE user_id = $1 AND id <> $2 AND name IS NOT NULL
        "#,
        user_id.0,
        named_tool_id.0,
    )
    .fetch_all(database)
    .await?;
    let taken_names: Vec<String> = taken_names.into_iter().map(String::from).collect();
    Ok(pick_free_name(name, &taken_names))
}

pub async fn pick_free_shared_name(
    database: &mut PgConnection,
    name: &str,
) -> sqlx::Result<String> {
    let taken_names = sqlx::query_scalar!("SELECT name FROM shared_tools")
        .fetch_all(database)
        .await?;
    Ok(pick_free_name(name, &taken_names))
}

fn pick_free_name(name: &str, taken_names: &[String]) -> String {
    let is_free = |candidate: &String| !taken_names.contains(candidate);
    std::iter::once(name.to_owned())
        .chain((2..).map(|number| format!("{name} {number}")))
        .find(is_free)
        .unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_gets_the_first_free_number() {
        let taken_names = ["Orbit", "Orbit 3"].map(str::to_owned);
        assert_eq!(pick_free_name("Orbit", &taken_names), "Orbit 2");
        assert_eq!(pick_free_name("Chords", &taken_names), "Chords");
    }
}
