use tokio::join;
use tracing::warn;

use super::{
    passage::{Passage, find_relevant_passages},
    source::{SourceId, find_or_insert_source, find_sources_of_subject},
    source_purpose::SourcePurpose,
    web_search::search_sources,
    wikipedia::find_wikipedia_article,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{Subject, SubjectTitle},
    server::{application_state::ApplicationState, configuration::AutomaticSources},
};

const MAXIMUM_PASSAGES: i64 = 8;

pub struct LookupTopic<'a> {
    pub title: &'a SubjectTitle,
    pub subject: Option<&'a Subject>,
    pub question: &'a str,
}

pub async fn gather_passages(
    state: &ApplicationState,
    user_id: UserId,
    topic: LookupTopic<'_>,
) -> sqlx::Result<Vec<Passage>> {
    let LookupTopic {
        title,
        subject,
        question,
    } = topic;
    let mut source_ids: Vec<SourceId> = match subject {
        Some(subject) => find_sources_of_subject(&state.database, user_id, subject.id)
            .await?
            .into_iter()
            .filter(|source| source.purpose == SourcePurpose::Explanation)
            .map(|source| source.id)
            .collect(),
        None => Vec::new(),
    };
    if source_ids.is_empty() {
        let (wikipedia_article, webpages) = join!(
            find_wikipedia_source(state, user_id, title),
            search_sources(state, user_id, title, SourcePurpose::Explanation),
        );
        source_ids.extend(wikipedia_article?);
        source_ids.extend(webpages.unwrap_or_else(|error| {
            warn!(%error, "continuing without web pages");
            Vec::new()
        }));
    }
    let query = format!("{} {question}", title.as_str());
    find_relevant_passages(
        &state.database,
        user_id,
        &source_ids,
        &query,
        MAXIMUM_PASSAGES,
    )
    .await
}

async fn find_wikipedia_source(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
) -> sqlx::Result<Option<SourceId>> {
    if state.configuration.automatic_sources == AutomaticSources::Disabled {
        return Ok(None);
    }
    let language = &state.configuration.wikipedia_language;
    match find_wikipedia_article(language, title.as_str()).await {
        Ok(Some(article)) => find_or_insert_source(&state.database, user_id, &article)
            .await
            .map(Some),
        Ok(None) => Ok(None),
        Err(error) => {
            warn!(%error, "continuing without a Wikipedia article");
            Ok(None)
        }
    }
}
