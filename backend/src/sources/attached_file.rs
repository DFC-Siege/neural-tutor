use std::collections::HashSet;

use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    passage::{
        Passage, PassageId, find_passages_of_source, insert_passages, split_lines_into_passages,
    },
    passage_ranking::take_most_relevant,
    source::{SourceId, SourceOrigin},
};
use crate::{
    accounts::user::UserId,
    privacy::{fingerprint::fingerprint_file, private::Private},
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_FILES: usize = 4;
const MAXIMUM_PASSAGES_PER_FILE: usize = 5_200;
const MAXIMUM_NAME_CHARACTERS: usize = 200;

#[derive(Deserialize)]
pub struct FileRequest {
    name: String,
    text: String,
}

pub struct AttachedFile {
    pub source_id: SourceId,
    pub name: String,
    pub passages: Vec<Passage>,
    fingerprint: Vec<u8>,
}

impl AttachedFile {
    pub fn parse_all(requests: &[FileRequest]) -> ApplicationResult<Vec<Self>> {
        if requests.len() > MAXIMUM_FILES {
            return Err(ApplicationError::InvalidInput("Add at most 4 files"));
        }
        let mut files: Vec<Self> = Vec::new();
        for request in requests {
            let file = Self::parse(request)?;
            if files
                .iter()
                .all(|other| other.fingerprint != file.fingerprint)
            {
                files.push(file);
            }
        }
        Ok(files)
    }

    fn parse(request: &FileRequest) -> ApplicationResult<Self> {
        let name: String = request
            .name
            .trim()
            .chars()
            .take(MAXIMUM_NAME_CHARACTERS)
            .collect();
        let contents = split_lines_into_passages(&request.text);
        if name.is_empty() || contents.is_empty() {
            return Err(ApplicationError::InvalidInput(
                "There is no readable text in this file",
            ));
        }
        if contents.len() > MAXIMUM_PASSAGES_PER_FILE {
            return Err(ApplicationError::InvalidInput(
                "There is too much text in this file",
            ));
        }
        let source_id = SourceId(Uuid::now_v7());
        let passages = contents
            .into_iter()
            .map(|content| Passage {
                id: PassageId(Uuid::now_v7()),
                source_id,
                source_title: name.clone(),
                content,
            })
            .collect();
        Ok(Self {
            fingerprint: fingerprint_file(&name, &request.text)?,
            source_id,
            name,
            passages,
        })
    }

    pub async fn recognize(&mut self, database: &PgPool, user_id: UserId) -> sqlx::Result<()> {
        let known_id = sqlx::query_scalar!(
            r#"
            SELECT id AS "id: SourceId" FROM sources WHERE user_id = $1 AND fingerprint = $2
            "#,
            user_id.0,
            self.fingerprint,
        )
        .fetch_optional(database)
        .await?;
        if let Some(source_id) = known_id {
            self.source_id = source_id;
            self.passages = find_passages_of_source(database, user_id, source_id).await?;
        }
        Ok(())
    }
}

pub fn pick_passages(passages: Vec<Passage>, query: &str, maximum_count: usize) -> Vec<Passage> {
    if passages.len() <= maximum_count {
        return passages;
    }
    let relevant_ids: HashSet<PassageId> =
        take_most_relevant(passages.clone(), query, maximum_count)
            .into_iter()
            .map(|passage| passage.id)
            .collect();
    passages
        .into_iter()
        .filter(|passage| relevant_ids.contains(&passage.id))
        .collect()
}

pub async fn insert_attached_files(
    database: &mut PgConnection,
    user_id: UserId,
    files: &[AttachedFile],
) -> sqlx::Result<Vec<SourceId>> {
    let mut source_ids = Vec::new();
    for file in files {
        source_ids.push(insert_attached_file(database, user_id, file).await?);
    }
    Ok(source_ids)
}

async fn insert_attached_file(
    database: &mut PgConnection,
    user_id: UserId,
    file: &AttachedFile,
) -> sqlx::Result<SourceId> {
    sqlx::query!(
        r#"
        INSERT INTO sources (id, user_id, title, origin)
        SELECT $1, $2, $3, $4
        WHERE NOT EXISTS (SELECT FROM sources WHERE user_id = $2 AND fingerprint = $5)
        ON CONFLICT DO NOTHING
        "#,
        file.source_id.0,
        user_id.0,
        Private(&file.name) as _,
        Private(SourceOrigin::Text) as _,
        file.fingerprint,
    )
    .execute(&mut *database)
    .await?;
    let source = sqlx::query!(
        r#"
        SELECT id AS "id: SourceId", fingerprint IS NULL AS "is_incomplete!"
        FROM sources
        WHERE user_id = $1 AND (fingerprint = $2 OR id = $3)
        ORDER BY fingerprint = $2 DESC NULLS LAST
        LIMIT 1
        "#,
        user_id.0,
        file.fingerprint,
        file.source_id.0,
    )
    .fetch_one(&mut *database)
    .await?;
    if source.is_incomplete {
        let passages = file.passages.iter();
        let passages = passages.map(|passage| (passage.id, passage.content.as_str()));
        insert_passages(database, source.id, passages).await?;
        sqlx::query!(
            "UPDATE sources SET fingerprint = $2 WHERE id = $1",
            source.id.0,
            file.fingerprint,
        )
        .execute(database)
        .await?;
    }
    Ok(source.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_parts_of_a_long_file_keep_their_order() {
        let source_id = SourceId(Uuid::now_v7());
        let passages = ["steam rises", "nothing", "steam engine steam"].map(|content| Passage {
            id: PassageId(Uuid::now_v7()),
            source_id,
            source_title: "Heat.pdf".to_owned(),
            content: content.to_owned(),
        });
        let pick = |maximum_count| {
            pick_passages(passages.to_vec(), "steam engine", maximum_count)
                .into_iter()
                .map(|passage| passage.content)
                .collect::<Vec<_>>()
        };
        assert_eq!(pick(3).len(), 3);
        assert_eq!(pick(2), ["steam rises", "steam engine steam"]);
    }
}
