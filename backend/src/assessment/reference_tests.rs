use serde::Serialize;
use sqlx::PgPool;
use tracing::warn;
use url::Url;

use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{Subject, SubjectId},
    server::application_state::ApplicationState,
    sources::{
        passage::find_relevant_passages,
        source::{Source, SourceOrigin, find_sources_of_subject},
        source_creation::find_sources_on_the_web,
        source_purpose::SourcePurpose,
    },
};

const MAXIMUM_PASSAGES: usize = 6;

#[derive(Serialize)]
pub struct ReferenceTest {
    title: String,
    url: Url,
}

pub async fn gather_example_questions(
    state: &ApplicationState,
    user_id: UserId,
    subject: &Subject,
) -> sqlx::Result<String> {
    let mut source_ids: Vec<_> = find_practice_tests(&state.database, user_id, subject.id)
        .await?
        .into_iter()
        .map(|source| source.id)
        .collect();
    if source_ids.is_empty() {
        source_ids = find_sources_on_the_web(state, user_id, subject, SourcePurpose::PracticeTest)
            .await
            .unwrap_or_else(|error| {
                warn!(error = %error.describe_for_log(), "continuing without published tests");
                Vec::new()
            });
    }
    let query = format!("{} question exercise calculate", subject.title.as_str());
    let passages = find_relevant_passages(
        &state.database,
        user_id,
        &source_ids,
        &query,
        MAXIMUM_PASSAGES,
    )
    .await?;
    Ok(passages
        .into_iter()
        .map(|passage| format!("{}\n\n", passage.content))
        .collect())
}

pub async fn find_reference_tests(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<ReferenceTest>> {
    let practice_tests = find_practice_tests(database, user_id, subject_id).await?;
    Ok(practice_tests
        .into_iter()
        .filter_map(|source| match source.origin.0 {
            SourceOrigin::Wikipedia { url } | SourceOrigin::Webpage { url } => {
                Some(ReferenceTest {
                    title: source.title,
                    url,
                })
            }
            SourceOrigin::Text => None,
        })
        .collect())
}

async fn find_practice_tests(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<Source>> {
    let mut sources = find_sources_of_subject(database, user_id, subject_id).await?;
    sources.retain(|source| source.purpose == SourcePurpose::PracticeTest);
    Ok(sources)
}
