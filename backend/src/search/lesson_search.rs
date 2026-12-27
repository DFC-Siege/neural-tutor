use serde::Serialize;
use sqlx::PgPool;
use tokio::task::spawn_blocking;

use super::text_matching::SearchWords;
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{SubjectId, find_subjects},
    learning::{inquiry::InquiryId, plan::chapter::ChapterId},
    privacy::private::Private,
    server::application_error::ApplicationResult,
};

const HEADING_WEIGHT: f32 = 1.0;
const EXPLANATION_WEIGHT: f32 = 0.7;
const MAXIMUM_SUBJECTS: usize = 5;
const MAXIMUM_LESSONS: usize = 12;

#[derive(Serialize)]
pub struct FoundSubject {
    id: SubjectId,
    title: String,
    summary: String,
}

#[derive(Serialize)]
pub struct FoundLesson {
    inquiry_id: InquiryId,
    chapter_id: Option<ChapterId>,
    subject_id: SubjectId,
    subject_title: String,
    question: String,
    excerpt: String,
}

struct StoredLesson {
    inquiry_id: InquiryId,
    chapter_id: Option<ChapterId>,
    subject_id: SubjectId,
    subject_title: String,
    question: String,
    explanation: String,
}

pub async fn search_subjects(
    database: &PgPool,
    user_id: UserId,
    words: &SearchWords,
) -> sqlx::Result<Vec<FoundSubject>> {
    let subjects = find_subjects(database, user_id).await?;
    let scored_subjects = subjects.into_iter().filter_map(|subject| {
        let score = combine_scores(words.score_each(subject.title.as_str()))?;
        let found_subject = FoundSubject {
            id: subject.id,
            title: subject.title.as_str().to_owned(),
            summary: subject.summary,
        };
        Some((score, found_subject))
    });
    Ok(take_best(scored_subjects.collect(), MAXIMUM_SUBJECTS))
}

pub async fn search_lessons(
    database: &PgPool,
    user_id: UserId,
    words: &SearchWords,
) -> ApplicationResult<Vec<FoundLesson>> {
    let lessons = sqlx::query_as!(
        StoredLesson,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.chapter_id AS "chapter_id: ChapterId",
            subjects.id AS "subject_id: SubjectId",
            subjects.title AS "subject_title: Private<String>",
            inquiries.question AS "question: Private<String>",
            inquiries.explanation AS "explanation: Private<String>"
        FROM inquiries
        JOIN subjects ON subjects.id = inquiries.subject_id
        WHERE inquiries.user_id = $1
        ORDER BY inquiries.created_at DESC
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?;
    let words = words.clone();
    let ranking = spawn_blocking(move || rank_lessons(lessons, &words));
    Ok(ranking.await.map_err(anyhow::Error::from)?)
}

fn rank_lessons(lessons: Vec<StoredLesson>, words: &SearchWords) -> Vec<FoundLesson> {
    let scored_lessons = lessons
        .into_iter()
        .filter_map(|lesson| Some((score_lesson(&lesson, words)?, lesson)));
    let best_lessons = take_best(scored_lessons.collect(), MAXIMUM_LESSONS);
    best_lessons
        .into_iter()
        .map(|lesson| FoundLesson {
            excerpt: find_excerpt(&lesson.explanation, words),
            inquiry_id: lesson.inquiry_id,
            chapter_id: lesson.chapter_id,
            subject_id: lesson.subject_id,
            subject_title: lesson.subject_title,
            question: lesson.question,
        })
        .collect()
}

fn score_lesson(lesson: &StoredLesson, words: &SearchWords) -> Option<f32> {
    let heading = format!("{} {}", lesson.subject_title, lesson.question);
    let scores = words
        .score_each(&heading)
        .into_iter()
        .zip(words.score_each(&lesson.explanation))
        .map(|(heading_score, explanation_score)| {
            f32::max(
                heading_score * HEADING_WEIGHT,
                explanation_score * EXPLANATION_WEIGHT,
            )
        })
        .collect();
    combine_scores(scores)
}

fn combine_scores(scores: Vec<f32>) -> Option<f32> {
    scores
        .iter()
        .all(|&score| score > 0.0)
        .then(|| scores.iter().sum())
}

fn take_best<Item>(mut scored_items: Vec<(f32, Item)>, maximum_count: usize) -> Vec<Item> {
    scored_items.sort_by(|(first, _), (second, _)| second.total_cmp(first));
    scored_items
        .into_iter()
        .take(maximum_count)
        .map(|(_, item)| item)
        .collect()
}

fn split_sentences(text: &str) -> impl Iterator<Item = &str> {
    text.lines().flat_map(|line| {
        line.split_inclusive(['。', '！', '？'])
            .flat_map(|part| part.split_inclusive(". "))
    })
}

fn find_excerpt(explanation: &str, words: &SearchWords) -> String {
    let scored_sentences = split_sentences(explanation)
        .filter(|sentence| sentence.contains(char::is_alphanumeric))
        .map(|sentence| {
            let text = sentence.trim().trim_start_matches(['#', '>', '-', ' ']);
            (words.score_each(sentence).iter().sum(), text.to_owned())
        });
    take_best(scored_sentences.collect(), 1)
        .pop()
        .unwrap_or_default()
}
