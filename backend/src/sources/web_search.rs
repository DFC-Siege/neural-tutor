use tokio::task::JoinSet;
use tracing::warn;

use super::{
    source::{NewSource, SourceId, find_or_insert_source},
    source_purpose::SourcePurpose,
    webpage::read_webpage,
};
use crate::{
    accounts::user::UserId,
    language_models::{
        language_model::LanguageModel, model_purpose::ModelPurpose,
        providers::web_search::SearchTarget,
    },
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const MAXIMUM_OPENED_PAGES: usize = 8;
const MAXIMUM_KEPT_PAGES: usize = 3;
const MINIMUM_PAGE_CHARACTERS: usize = 500;

pub async fn search_sources(
    state: &ApplicationState,
    user_id: UserId,
    topic: &str,
    purpose: SourcePurpose,
) -> ApplicationResult<Vec<SourceId>> {
    let Some(language_model) =
        LanguageModel::for_purpose(state, user_id, ModelPurpose::WebSearch).await?
    else {
        return Ok(Vec::new());
    };
    let request = format!("{}\nSubject: {}", describe_request(purpose), topic);
    let mut readers = JoinSet::new();
    for (position, url) in language_model
        .search_web(request, SearchTarget::Pages)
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
            Err(error) => {
                warn!(error = %error.describe_for_log(), "skipping a page that was found");
            }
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
        SourcePurpose::Curriculum => {
            "Find published curricula, course outlines, syllabi or tables of contents of good textbooks \
             that show in which order this subject is taught to someone who starts with it."
        }
    }
}
