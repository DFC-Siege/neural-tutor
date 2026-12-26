use serde::Serialize;
use sqlx::PgPool;

use super::inquiry::count_inquiries_by_subject;
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::{Category, find_categories},
        connection::{SubjectConnection, find_subject_connections},
        subject::{Subject, find_subjects},
    },
};

#[derive(Serialize)]
pub struct KnowledgeOverview {
    pub subjects: Vec<SubjectOverview>,
    pub connections: Vec<SubjectConnection>,
    pub categories: Vec<Category>,
}

#[derive(Serialize)]
pub struct SubjectOverview {
    #[serde(flatten)]
    pub subject: Subject,
    pub progress: SubjectProgress,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SubjectProgress {
    Discovered,
    Explored { inquiry_count: i64 },
}

pub async fn load_knowledge_overview(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<KnowledgeOverview> {
    Ok(KnowledgeOverview {
        subjects: find_subject_overviews(database, user_id).await?,
        connections: find_subject_connections(database, user_id).await?,
        categories: find_categories(database, user_id).await?,
    })
}

async fn find_subject_overviews(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<SubjectOverview>> {
    let subjects = find_subjects(database, user_id).await?;
    let inquiry_counts = count_inquiries_by_subject(database, user_id).await?;

    Ok(subjects
        .into_iter()
        .map(|subject| SubjectOverview {
            progress: match inquiry_counts.get(&subject.id) {
                Some(&inquiry_count) => SubjectProgress::Explored { inquiry_count },
                None => SubjectProgress::Discovered,
            },
            subject,
        })
        .collect())
}
