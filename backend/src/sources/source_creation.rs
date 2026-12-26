use schemars::JsonSchema;
use serde::Deserialize;
use url::Url;

use super::{
    source::{NewSource, SourceId, SourceOrigin, find_or_insert_source, link_source_to_subject},
    source_purpose::SourcePurpose,
    web_search::search_sources,
    webpage::read_webpage,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{Subject, SubjectId, find_subject_by_id},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceRequest {
    Webpage { url: String },
    Text { title: String, content: String },
}

pub async fn add_source_to_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    request: SourceRequest,
) -> ApplicationResult<SourceId> {
    find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let source = match request {
        SourceRequest::Webpage { url } => {
            let url = Url::parse(url.trim())
                .map_err(|_| ApplicationError::InvalidInput("Enter a complete web address"))?;
            read_webpage(url).await?
        }
        SourceRequest::Text { title, content } => create_text_source(&title, &content)?,
    };
    let source_id = find_or_insert_source(&state.database, user_id, &source).await?;
    let mut database = state.database.acquire().await?;
    link_source_to_subject(
        &mut database,
        user_id,
        subject_id,
        source_id,
        SourcePurpose::Explanation,
    )
    .await?;
    Ok(source_id)
}

pub async fn find_sources_on_the_web(
    state: &ApplicationState,
    user_id: UserId,
    subject: &Subject,
    purpose: SourcePurpose,
) -> ApplicationResult<Vec<SourceId>> {
    let source_ids = search_sources(state, user_id, subject.title.as_str(), purpose).await?;
    let mut database = state.database.acquire().await?;
    for &source_id in &source_ids {
        link_source_to_subject(&mut database, user_id, subject.id, source_id, purpose).await?;
    }
    Ok(source_ids)
}

fn create_text_source(title: &str, content: &str) -> ApplicationResult<NewSource> {
    let (title, content) = (title.trim(), content.trim());
    if title.is_empty() || content.is_empty() {
        return Err(ApplicationError::InvalidInput(
            "Enter a title and some text",
        ));
    }
    Ok(NewSource {
        title: title.to_owned(),
        origin: SourceOrigin::Text,
        content: content.to_owned(),
    })
}
