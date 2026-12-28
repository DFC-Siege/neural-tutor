use serde::Serialize;
use sqlx::PgPool;

use crate::{
    accounts::user::UserId,
    assessment::mastery::{Mastery, find_masteries},
    knowledge_graph::{
        category::{Category, find_categories},
        connection::{SubjectConnection, find_subject_connections},
        subject::{Subject, find_subjects},
    },
    learning::{
        inquiry::count_inquiries_by_subject,
        related_subjects::teaching_place::{TeachingPlace, find_subjects_taught_elsewhere},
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
    TaughtElsewhere {
        place: TeachingPlace,
    },
    Explored {
        inquiry_count: i64,
        mastery: Option<Mastery>,
    },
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
    let teaching_places = find_subjects_taught_elsewhere(database, user_id).await?;
    let mut masteries = find_masteries(database, user_id).await?;

    Ok(subjects
        .into_iter()
        .map(|subject| SubjectOverview {
            progress: match inquiry_counts.get(&subject.id) {
                Some(&inquiry_count) => SubjectProgress::Explored {
                    inquiry_count,
                    mastery: masteries.remove(&subject.id),
                },
                None => teaching_places
                    .get(&subject.id)
                    .map_or(SubjectProgress::Discovered, |&place| {
                        SubjectProgress::TaughtElsewhere { place }
                    }),
            },
            subject,
        })
        .collect())
}
