use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::user::UserId;

const WORDING_INSTRUCTIONS: &str = "\n\n\
Think in the language you write in, and never translate word for word from English. For every \
term, use the word that people who practise or teach this subject in that language really use in \
this context. The literal translation is often a different word: the body of a guitar is \
'klankkast' in Dutch, not 'lichaam'. When you do not know an established word, describe the thing \
in ordinary words instead of inventing a term. Keep a foreign term only when people in the field \
use it themselves, and explain it once. Words and examples of a language the learner is learning \
stay in that language. This also holds for terms from sources in another language, and for new \
titles, cards and exercises. Before you answer, check that every sentence makes sense to a native \
speaker who does not know the English term behind it.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "language")]
pub enum Language {
    #[serde(rename = "en")]
    #[sqlx(rename = "en")]
    English,
    #[serde(rename = "nl")]
    #[sqlx(rename = "nl")]
    Dutch,
    #[serde(rename = "de")]
    #[sqlx(rename = "de")]
    German,
    #[serde(rename = "fr")]
    #[sqlx(rename = "fr")]
    French,
    #[serde(rename = "es")]
    #[sqlx(rename = "es")]
    Spanish,
}

impl Language {
    fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Dutch => "Dutch",
            Self::German => "German",
            Self::French => "French",
            Self::Spanish => "Spanish",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Dutch => "nl",
            Self::German => "de",
            Self::French => "fr",
            Self::Spanish => "es",
        }
    }
}

pub async fn save_language(
    database: &PgPool,
    user_id: UserId,
    language: Option<Language>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET language = $2 WHERE id = $1",
        user_id.0,
        language as Option<Language>,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_language(database: &PgPool, user_id: UserId) -> sqlx::Result<Option<Language>> {
    sqlx::query_scalar!(
        r#"SELECT language AS "language: Language" FROM users WHERE id = $1"#,
        user_id.0,
    )
    .fetch_one(database)
    .await
}

pub async fn find_writing_instructions(database: &PgPool, user_id: UserId) -> sqlx::Result<String> {
    let language = find_language(database, user_id).await?;
    let chosen_language = language.map_or(String::new(), describe_language);
    Ok(format!("{chosen_language}{WORDING_INSTRUCTIONS}"))
}

fn describe_language(language: Language) -> String {
    let name = language.name();
    format!(
        "\n\nThe learner chose {name} as their language, which goes before every other rule about \
         the language to write in. Write everything for the learner in {name}, including new \
         titles, even when the question, the subject title, the sources or earlier answers are in \
         another language. Use another language only when the learner asks for it, and for words \
         and examples of a language they are learning. Copy quotes and known titles, categories \
         and tool names exactly as they are."
    )
}
