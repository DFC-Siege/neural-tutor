use tokio::task::JoinSet;
use tracing::warn;

use super::{
    source::{NewSource, SourceId, find_or_insert_source},
    source_purpose::SourcePurpose,
    webpage::read_webpage,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectTitle,
    language_models::language_model::LanguageModel,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const MAXIMUM_OPENED_PAGES: usize = 8;
const MAXIMUM_KEPT_PAGES: usize = 3;
const MINIMUM_PAGE_CHARACTERS: usize = 500;

pub async fn search_sources(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
    purpose: SourcePurpose,
) -> ApplicationResult<Vec<SourceId>> {
    let Some(language_model) = LanguageModel::for_web_search(state, user_id).await? else {
        return Ok(Vec::new());
    };
    let request = format!("{}\nSubject: {}", describe_request(purpose), title.as_str());
    let mut readers = JoinSet::new();
    for (position, url) in language_model
        .search_web(request)
        .await?
        .into_iter()
        .take(MAXIMUM_OPENED_PAGES)
        .enumerate()
    {
        readers.spawn(async move { (position, read_webpage(url).await) });
    }
    let mut pages: Vec<(usize, NewSource)> = Vec::new();
    while let Some(Ok((position, page))) = readers.join_next().await {
        match page {
            Ok(page) if page.content.chars().count() >= MINIMUM_PAGE_CHARACTERS => {
                pages.push((position, page));
            }
            Ok(_) => {}
            Err(error) => warn!(%error, "skipping a page that was found"),
        }
    }
    pages.sort_by_key(|(position, _)| *position);

    let mut source_ids = Vec::new();
    for (_, page) in pages.into_iter().take(MAXIMUM_KEPT_PAGES) {
        source_ids.push(find_or_insert_source(&state.database, user_id, &page).await?);
    }
    Ok(source_ids)
}

fn describe_request(purpose: SourcePurpose) -> &'static str {
    match purpose {
        SourcePurpose::Explanation => {
            "Find reliable pages that explain this subject to someone who learns it."
        }
        SourcePurpose::PracticeTest => {
            "Find published practice tests, exercises or old exam questions about this subject, with \
             the questions readable on the page itself."
        }
    }
}
