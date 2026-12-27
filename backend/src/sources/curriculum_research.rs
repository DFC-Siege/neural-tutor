use tokio::join;
use tracing::warn;

use super::{
    lookup::find_wikipedia_source,
    passage::{Passage, find_relevant_passages},
    source::SourceId,
    source_purpose::SourcePurpose,
    web_search::search_sources,
};
use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectTitle,
    server::application_state::ApplicationState,
};

const MAXIMUM_PASSAGES: usize = 12;

pub struct CurriculumResearch {
    pub curriculum_ids: Vec<SourceId>,
    pub passages: Vec<Passage>,
}

pub async fn research_curriculum(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
) -> sqlx::Result<CurriculumResearch> {
    let (wikipedia_article, curricula) = join!(
        find_wikipedia_source(state, user_id, title),
        search_sources(state, user_id, title.as_str(), SourcePurpose::Curriculum),
    );
    let curriculum_ids = curricula.unwrap_or_else(|error| {
        warn!(error = %error.describe_for_log(), "continuing without published curricula");
        Vec::new()
    });
    let mut source_ids = curriculum_ids.clone();
    source_ids.extend(wikipedia_article?);
    let query = format!("{} course curriculum chapter introduction", title.as_str());
    let passages = find_relevant_passages(
        &state.database,
        user_id,
        &source_ids,
        &query,
        MAXIMUM_PASSAGES,
    )
    .await?;
    Ok(CurriculumResearch {
        curriculum_ids,
        passages,
    })
}
