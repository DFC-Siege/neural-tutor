use sqlx::PgConnection;

use super::{
    subject_suggestion::{connect_suggesting_subjects, insert_suggestion},
    teaching_place::{TeachingPlace, insert_teaching_place, still_exists},
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        classification::classify_subject,
        connection::{
            SubjectConnection, SubjectConnectionKind, are_connected, insert_subject_connection,
        },
        subject::{SubjectId, SubjectTitle, find_or_insert_subject, find_subject_by_title},
    },
    learning::lessons::lesson::RelatedSubject,
};

pub struct TeachingPlaces<'a> {
    pub this_lesson: TeachingPlace,
    pub known: &'a [TeachingPlace],
}

impl TeachingPlaces<'_> {
    fn find(&self, related_subject: &RelatedSubject) -> Option<TeachingPlace> {
        match *related_subject.taught_at_places.first()? {
            0 => Some(self.this_lesson),
            number => self.known.get(number - 1).copied(),
        }
    }
}

pub async fn save_related_subject(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    related_subject: &RelatedSubject,
    places: &TeachingPlaces<'_>,
) -> sqlx::Result<()> {
    let Ok(title) = SubjectTitle::parse(&related_subject.title) else {
        return Ok(());
    };
    let known_subject = find_subject_by_title(&mut *database, user_id, &title).await?;
    if known_subject
        .as_ref()
        .is_some_and(|subject| subject.id == subject_id)
    {
        return Ok(());
    }
    let place = match places.find(related_subject) {
        Some(place) if still_exists(&mut *database, user_id, place).await? => Some(place),
        _ => None,
    };
    if known_subject.is_none() && place.is_none() {
        return insert_suggestion(database, user_id, subject_id, &title, related_subject).await;
    }

    let summary = &related_subject.summary;
    let related = find_or_insert_subject(&mut *database, user_id, &title, summary).await?;
    connect_suggesting_subjects(&mut *database, user_id, &related).await?;
    if related.category_ids.is_empty() {
        let classification = &related_subject.classification;
        classify_subject(&mut *database, user_id, related.id, classification).await?;
    }
    let connection = SubjectConnection {
        from_subject_id: subject_id,
        to_subject_id: related.id,
        kind: related_subject.connection_kind,
    };
    insert_subject_connection(&mut *database, user_id, &connection).await?;
    match place {
        Some(place) => save_place(database, user_id, related.id, place).await,
        None => Ok(()),
    }
}

pub async fn save_place(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    place: TeachingPlace,
) -> sqlx::Result<()> {
    if place.subject_id() == subject_id {
        return Ok(());
    }
    insert_teaching_place(&mut *database, user_id, subject_id, place).await?;
    if are_connected(&mut *database, user_id, subject_id, place.subject_id()).await? {
        return Ok(());
    }
    let connection = SubjectConnection {
        from_subject_id: subject_id,
        to_subject_id: place.subject_id(),
        kind: SubjectConnectionKind::PartOf,
    };
    insert_subject_connection(database, user_id, &connection).await
}
