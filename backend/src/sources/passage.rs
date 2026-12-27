use std::collections::HashSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{passage_ranking::take_most_relevant, source::SourceId};
use crate::{accounts::user::UserId, privacy::private::Private};

const MAXIMUM_PASSAGE_CHARACTERS: usize = 800;
const MAXIMUM_PASSAGES_PER_SOURCE: usize = 500;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct PassageId(pub Uuid);

#[derive(Clone, Serialize)]
pub struct Passage {
    pub id: PassageId,
    pub source_id: SourceId,
    pub source_title: String,
    pub content: String,
}

pub fn split_into_passages(content: &str) -> Vec<String> {
    let mut passages = split_words(content);
    passages.truncate(MAXIMUM_PASSAGES_PER_SOURCE);
    passages
}

pub fn split_lines_into_passages(content: &str) -> Vec<String> {
    let mut passages = vec![String::new()];
    let mut character_count = 0;
    let lines = content.lines().map(str::trim_end).flat_map(|line| {
        match line.chars().count() < MAXIMUM_PASSAGE_CHARACTERS {
            true => vec![line.to_owned()],
            false => split_words(line),
        }
    });
    for line in lines {
        let line_length = line.chars().count() + 1;
        if character_count + line_length > MAXIMUM_PASSAGE_CHARACTERS {
            passages.push(String::new());
            character_count = 0;
        }
        character_count += line_length;
        if let Some(passage) = passages.last_mut() {
            passage.push_str(&line);
            passage.push('\n');
        }
    }
    passages.retain(|passage| !passage.trim().is_empty());
    passages
}

fn split_words(content: &str) -> Vec<String> {
    let mut passages: Vec<String> = Vec::new();
    let mut current_passage = String::new();
    let words = content.split_whitespace().flat_map(split_long_word);
    for word in words {
        let would_overflow =
            current_passage.chars().count() + word.chars().count() >= MAXIMUM_PASSAGE_CHARACTERS;
        if would_overflow && !current_passage.is_empty() {
            passages.push(std::mem::take(&mut current_passage));
        }
        if !current_passage.is_empty() {
            current_passage.push(' ');
        }
        current_passage.push_str(&word);
    }
    if !current_passage.is_empty() {
        passages.push(current_passage);
    }
    passages
}

fn split_long_word(word: &str) -> Vec<String> {
    let characters: Vec<char> = word.chars().collect();
    characters
        .chunks(MAXIMUM_PASSAGE_CHARACTERS)
        .map(String::from_iter)
        .collect()
}

pub async fn insert_passages(
    database: &mut PgConnection,
    source_id: SourceId,
    passages: impl Iterator<Item = (PassageId, &str)>,
) -> sqlx::Result<()> {
    let (ids, contents): (Vec<Uuid>, Vec<Vec<u8>>) = passages
        .map(|(id, content)| Ok((id.0, Private(content).seal()?)))
        .collect::<anyhow::Result<Vec<_>>>()
        .map_err(|error| sqlx::Error::Encode(error.into()))?
        .into_iter()
        .unzip();
    sqlx::query!(
        r#"
        INSERT INTO source_passages (id, source_id, position, content)
        SELECT id, $2, position, content
        FROM unnest($1::uuid[], $3::bytea[]) WITH ORDINALITY AS passage (id, content, position)
        ON CONFLICT (id) DO NOTHING
        "#,
        &ids,
        source_id.0,
        &contents,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn lock_existing_passages(
    database: &mut PgConnection,
    passages: &[Passage],
) -> sqlx::Result<HashSet<PassageId>> {
    let ids: Vec<Uuid> = passages.iter().map(|passage| passage.id.0).collect();
    let existing_ids = sqlx::query_scalar!(
        r#"
        SELECT id AS "id: PassageId"
        FROM source_passages
        WHERE id = ANY($1)
        FOR KEY SHARE
        "#,
        &ids,
    )
    .fetch_all(database)
    .await?;
    Ok(existing_ids.into_iter().collect())
}

pub async fn find_relevant_passages(
    database: &PgPool,
    user_id: UserId,
    source_ids: &[SourceId],
    query: &str,
    maximum_count: usize,
) -> sqlx::Result<Vec<Passage>> {
    let source_ids: Vec<Uuid> = source_ids.iter().map(|id| id.0).collect();
    let passages = sqlx::query_as!(
        Passage,
        r#"
        SELECT
            source_passages.id AS "id: PassageId",
            sources.id AS "source_id: SourceId",
            sources.title AS "source_title: Private<String>",
            source_passages.content AS "content: Private<String>"
        FROM source_passages
        JOIN sources ON sources.id = source_passages.source_id
        WHERE sources.user_id = $1 AND sources.id = ANY($2)
        ORDER BY source_passages.position, sources.id
        "#,
        user_id.0,
        &source_ids,
    )
    .fetch_all(database)
    .await?;
    Ok(take_most_relevant(passages, query, maximum_count))
}

pub async fn find_passages_of_source(
    database: &PgPool,
    user_id: UserId,
    source_id: SourceId,
) -> sqlx::Result<Vec<Passage>> {
    find_relevant_passages(database, user_id, &[source_id], "", usize::MAX).await
}

pub async fn find_passages_by_ids(
    database: &PgPool,
    user_id: UserId,
    passage_ids: &[PassageId],
) -> sqlx::Result<Vec<Passage>> {
    let passage_ids: Vec<Uuid> = passage_ids.iter().map(|id| id.0).collect();
    sqlx::query_as!(
        Passage,
        r#"
        SELECT
            source_passages.id AS "id: PassageId",
            sources.id AS "source_id: SourceId",
            sources.title AS "source_title: Private<String>",
            source_passages.content AS "content: Private<String>"
        FROM source_passages
        JOIN sources ON sources.id = source_passages.source_id
        WHERE sources.user_id = $1 AND source_passages.id = ANY($2)
        ORDER BY array_position($2, source_passages.id)
        "#,
        user_id.0,
        &passage_ids,
    )
    .fetch_all(database)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_content_is_split_without_losing_words() {
        let content = "entropy grows ".repeat(200);
        let passages = split_into_passages(&content);
        assert!(passages.len() > 1);
        assert!(
            passages
                .iter()
                .all(|passage| passage.chars().count() <= MAXIMUM_PASSAGE_CHARACTERS)
        );
        assert_eq!(passages.join(" "), content.trim());
    }

    #[test]
    fn files_keep_their_lines() {
        let line = "    indented = 1";
        let content = format!("{line}\n").repeat(100);
        let passages = split_lines_into_passages(&content);
        assert_eq!(passages.concat(), content);
        assert!(passages.len() > 1);
        let long_line = "word ".repeat(1_000);
        let passages = split_lines_into_passages(&long_line);
        assert_eq!(passages.concat().split_whitespace().count(), 1_000);
        assert!(split_lines_into_passages(" \n\n").is_empty());
    }

    #[test]
    fn empty_content_has_no_passages() {
        assert!(split_into_passages(" \n ").is_empty());
    }
}
