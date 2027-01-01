use tracing::warn;

use super::{
    passage::{Passage, find_relevant_passages},
    source::{SourceId, find_or_insert_source, find_sources_of_subject},
    source_purpose::SourcePurpose,
    web_search::search_sources,
    wikipedia::find_wikipedia_article,
};
use crate::{
    accounts::{
        language::{Language, find_language},
        user::UserId,
    },
    knowledge_graph::subject::{Subject, SubjectTitle},
    server::{
        application_error::describe_without_address, application_state::ApplicationState,
        configuration::AutomaticSources,
    },
};

const MAXIMUM_PASSAGES: usize = 8;

pub struct LookupTopic<'a> {
    pub title: &'a SubjectTitle,
    pub subject: Option<&'a Subject>,
    pub question: &'a str,
    pub focus: LookupFocus<'a>,
}

pub enum LookupFocus<'a> {
    Subject,
    Chapter(&'a str),
    AttachedFiles,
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
        focus,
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
    let has_no_sources = source_ids.is_empty();
    if has_no_sources && !matches!(focus, LookupFocus::AttachedFiles) {
        source_ids.extend(find_wikipedia_source(state, user_id, title).await?);
    }
    let web_topic = match focus {
        LookupFocus::Chapter(chapter_title) => Some(format!("{}: {chapter_title}", title.as_str())),
        LookupFocus::Subject if has_no_sources => Some(title.as_str().to_owned()),
        LookupFocus::Subject | LookupFocus::AttachedFiles => None,
    };
    if let Some(web_topic) = web_topic {
        let webpages = search_sources(state, user_id, &web_topic, SourcePurpose::Explanation).await;
        source_ids.extend(webpages.unwrap_or_else(|error| {
            warn!(error = %error.describe_for_log(), "continuing without web pages");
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

pub async fn find_wikipedia_source(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
) -> sqlx::Result<Option<SourceId>> {
    if state.configuration.automatic_sources == AutomaticSources::Disabled {
        return Ok(None);
    }
    let chosen_language = find_language(&state.database, user_id).await?;
    let server_language = &state.configuration.wikipedia_language;
    for language in order_languages(chosen_language, server_language) {
        match find_wikipedia_article(language, title.as_str()).await {
            Ok(Some(article)) => {
                return find_or_insert_source(&state.database, user_id, &article)
                    .await
                    .map(Some);
            }
            Ok(None) => {}
            Err(error) => warn!(
                error = describe_without_address(&error),
                language, "could not search Wikipedia"
            ),
        }
    }
    Ok(None)
}

fn order_languages(chosen_language: Option<Language>, server_language: &str) -> Vec<&str> {
    let mut languages: Vec<&str> = chosen_language.map(Language::code).into_iter().collect();
    if !languages.contains(&server_language) {
        languages.push(server_language);
    }
    languages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_of_the_learner_is_searched_first() {
        for (chosen_language, server_language, languages) in [
            (Some(Language::Dutch), "en", vec!["nl", "en"]),
            (Some(Language::Dutch), "nl", vec!["nl"]),
            (None, "en", vec!["en"]),
        ] {
            assert_eq!(order_languages(chosen_language, server_language), languages);
        }
    }
}
