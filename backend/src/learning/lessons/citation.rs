use std::collections::{HashMap, HashSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
    privacy::private::Private,
    sources::{
        passage::{Passage, PassageId},
        source::SourceOrigin,
    },
};

const MINIMUM_QUOTE_WORDS: usize = 3;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProposedCitation {
    pub passage_number: usize,
    pub quote: String,
}

pub struct VerifiedCitation<'a> {
    pub passage_id: PassageId,
    pub number: usize,
    pub quote: &'a str,
}

#[derive(Serialize)]
pub struct Citation {
    pub number: i32,
    pub quote: String,
    pub source_title: String,
    pub source_origin: Private<SourceOrigin>,
}

pub fn verify_citations<'a>(
    passages: &[Passage],
    proposed_citations: &'a [ProposedCitation],
) -> Vec<VerifiedCitation<'a>> {
    proposed_citations
        .iter()
        .filter_map(|citation| {
            let passage = passages.get(citation.passage_number.checked_sub(1)?)?;
            contains_quote(&passage.content, &citation.quote).then_some(VerifiedCitation {
                passage_id: passage.id,
                number: citation.passage_number,
                quote: citation.quote.trim(),
            })
        })
        .collect()
}

pub fn remove_unverified_markers(explanation: &str, citations: &[VerifiedCitation]) -> String {
    let sections: Vec<String> = explanation
        .split('`')
        .enumerate()
        .map(|(position, section)| {
            let is_code = position % 2 == 1;
            match is_code {
                true => section.to_owned(),
                false => remove_unverified_markers_from_prose(section, citations),
            }
        })
        .collect();
    sections.join("`")
}

fn remove_unverified_markers_from_prose(prose: &str, citations: &[VerifiedCitation]) -> String {
    let mut result = String::new();
    let mut remaining = prose;
    while let Some(start) = remaining.find('[') {
        let after_bracket = &remaining[start + 1..];
        match split_marker(after_bracket) {
            Some((number, after_marker)) if is_unverified(number, citations) => {
                result.push_str(remaining[..start].trim_end_matches(' '));
                remaining = after_marker;
            }
            _ => {
                result.push_str(&remaining[..=start]);
                remaining = after_bracket;
            }
        }
    }
    result + remaining
}

fn split_marker(text: &str) -> Option<(usize, &str)> {
    let (number, after_marker) = text.split_once(']')?;
    let is_link = after_marker.starts_with('(');
    match is_link {
        true => None,
        false => Some((number.parse().ok()?, after_marker)),
    }
}

fn is_unverified(number: usize, citations: &[VerifiedCitation]) -> bool {
    citations.iter().all(|citation| citation.number != number)
}

fn contains_quote(content: &str, quote: &str) -> bool {
    let quote = normalize_words(quote);
    quote.split_whitespace().count() >= MINIMUM_QUOTE_WORDS
        && normalize_words(content).contains(&quote)
}

fn normalize_words(text: &str) -> String {
    let words: Vec<String> = text
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!(" {} ", words.join(" "))
}

pub async fn insert_citations(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
    citations: &[VerifiedCitation<'_>],
) -> sqlx::Result<()> {
    let mut known_quotes = HashSet::new();
    let new_citations = citations
        .iter()
        .filter(|citation| known_quotes.insert((citation.passage_id, citation.quote)));
    for citation in new_citations {
        sqlx::query!(
            r#"
            INSERT INTO citations (id, inquiry_id, passage_id, number, quote)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            Uuid::now_v7(),
            inquiry_id.0,
            citation.passage_id.0,
            citation.number as i32,
            Private(citation.quote) as _,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_citations_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<HashMap<InquiryId, Vec<Citation>>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            citations.inquiry_id AS "inquiry_id: InquiryId",
            citations.number,
            citations.quote AS "quote: Private<String>",
            sources.title AS "source_title: Private<String>",
            sources.origin AS "source_origin: Private<SourceOrigin>"
        FROM citations
        JOIN inquiries ON inquiries.id = citations.inquiry_id
        JOIN source_passages ON source_passages.id = citations.passage_id
        JOIN sources ON sources.id = source_passages.source_id
        WHERE inquiries.user_id = $1 AND inquiries.subject_id = $2
        ORDER BY citations.number
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;

    let mut citations: HashMap<InquiryId, Vec<Citation>> = HashMap::new();
    for row in rows {
        citations.entry(row.inquiry_id).or_default().push(Citation {
            number: row.number,
            quote: row.quote.0,
            source_title: row.source_title.0,
            source_origin: row.source_origin,
        });
    }
    Ok(citations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::source::SourceId;

    fn example_passage() -> Passage {
        Passage {
            id: PassageId(Uuid::nil()),
            source_id: SourceId(Uuid::nil()),
            source_title: "Entropy".to_owned(),
            content: "Entropy counts the \u{201c}possible\u{201d} arrangements.".to_owned(),
        }
    }

    fn propose(passage_number: usize, quote: &str) -> ProposedCitation {
        ProposedCitation {
            passage_number,
            quote: quote.to_owned(),
        }
    }

    #[test]
    fn only_quotes_from_the_numbered_passage_are_accepted() {
        let proposed_citations = [
            propose(1, "counts the \"possible\" arrangements"),
            propose(1, "entropy always decreases quickly"),
            propose(1, "tropy counts the possible"),
            propose(1, "the"),
            propose(0, "counts the possible"),
            propose(2, "counts the possible"),
        ];
        let citations = verify_citations(&[example_passage()], &proposed_citations);
        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].quote, "counts the \"possible\" arrangements");
    }

    #[test]
    fn markers_without_a_verified_quote_are_removed() {
        let proposed_citations = [propose(1, "counts the possible")];
        let citations = verify_citations(&[example_passage()], &proposed_citations);
        let explanation = remove_unverified_markers(
            "It counts [1]. It grows [2][7].[3] See [4](https://example.com) and `list[2]`.",
            &citations,
        );
        assert_eq!(
            explanation,
            "It counts [1]. It grows. See [4](https://example.com) and `list[2]`."
        );
    }
}
