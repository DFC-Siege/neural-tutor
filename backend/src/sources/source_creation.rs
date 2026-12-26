use schemars::JsonSchema;
use serde::Deserialize;
use url::Url;

use super::{
    source::{NewSource, SourceId, SourceOrigin, find_or_insert_source, link_source_to_subject},
    webpage::read_webpage,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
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
    link_source_to_subject(&mut database, user_id, subject_id, source_id).await?;
    Ok(source_id)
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
