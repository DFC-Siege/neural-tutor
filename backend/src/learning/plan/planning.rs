use sqlx::PgPool;

use super::{
    chapter::{
        Chapter, MAXIMUM_CHAPTERS, append_chapters, find_chapters, remove_unopened_chapters,
    },
    learning_plan::{LearningWish, find_learning_plan, insert_or_update_learning_plan},
    plan_basis::PlanBasis,
    plan_draft::{PlanContext, PlanDraft, build_plan_prompt},
};
use crate::{
    accounts::{language::find_writing_instructions, user::UserId},
    knowledge_graph::{
        category::find_category_paths,
        classification::classify_subject,
        connection::{
            SubjectConnection, SubjectConnectionKind, are_connected, insert_subject_connection,
        },
        subject::{SubjectId, SubjectTitle, find_or_insert_subject, find_subject_by_id},
    },
    language_models::language_model::LanguageModel,
    learning::{
        lessons::saved_lesson::lock_knowledge_graph,
        question_attachments::QuestionAttachments,
        related_subjects::subject_suggestion::connect_suggesting_subjects,
        requested_subject::{RequestedSubject, find_requested_subject},
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
    sources::{
        curriculum_research::{CurriculumResearch, research_curriculum},
        source::link_source_to_subject,
        source_purpose::SourcePurpose,
    },
};

struct PlanTopic<'a> {
    request: &'a SubjectTitle,
    title: &'a SubjectTitle,
    basis: PlanBasis,
}

struct NewPlan<'a> {
    title: &'a SubjectTitle,
    basis: &'a PlanBasis,
    wish: &'a LearningWish,
    draft: PlanDraft,
    research: &'a CurriculumResearch,
}

pub async fn plan_requested_subject(
    state: &ApplicationState,
    user_id: UserId,
    request: &SubjectTitle,
    wish: &LearningWish,
) -> ApplicationResult<SubjectId> {
    let database = &state.database;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let RequestedSubject { title, subject } = find_requested_subject(
        database,
        user_id,
        &language_model,
        request,
        &QuestionAttachments::default(),
    )
    .await?;
    if let Some(subject) = subject
        && find_learning_plan(database, user_id, subject.id)
            .await?
            .is_some()
    {
        return Ok(subject.id);
    }
    let topic = PlanTopic {
        request,
        title: &title,
        basis: PlanBasis::New,
    };
    create_plan(state, user_id, &language_model, topic, wish).await
}

pub async fn plan_subject_again(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    wish: &LearningWish,
) -> ApplicationResult<()> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let topic = PlanTopic {
        request: &subject.title,
        title: &subject.title,
        basis: find_learning_plan(database, user_id, subject_id)
            .await?
            .map_or(PlanBasis::New, PlanBasis::Revision),
    };
    create_plan(state, user_id, &language_model, topic, wish).await?;
    Ok(())
}

pub async fn extend_plan(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    request: &SubjectTitle,
    wish: &LearningWish,
) -> ApplicationResult<()> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let plan = find_learning_plan(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    require_space_for_chapters(&plan.chapters)?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let topic = PlanTopic {
        request,
        title: &subject.title,
        basis: PlanBasis::Extension(plan),
    };
    create_plan(state, user_id, &language_model, topic, wish).await?;
    Ok(())
}

pub async fn continue_in_new_plan(
    state: &ApplicationState,
    user_id: UserId,
    earlier_subject_id: SubjectId,
    request: &SubjectTitle,
    wish: &LearningWish,
) -> ApplicationResult<SubjectId> {
    let database = &state.database;
    find_learning_plan(database, user_id, earlier_subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let RequestedSubject { title, subject } = find_requested_subject(
        database,
        user_id,
        &language_model,
        request,
        &QuestionAttachments::default(),
    )
    .await?;
    if let Some(subject) = subject
        && find_learning_plan(database, user_id, subject.id)
            .await?
            .is_some()
    {
        return Err(ApplicationError::InvalidInput(
            "You already have a plan for this subject. Add to that plan instead",
        ));
    }
    let topic = PlanTopic {
        request,
        title: &title,
        basis: PlanBasis::ContinuationOf(earlier_subject_id),
    };
    create_plan(state, user_id, &language_model, topic, wish).await
}

async fn create_plan(
    state: &ApplicationState,
    user_id: UserId,
    language_model: &LanguageModel,
    topic: PlanTopic<'_>,
    wish: &LearningWish,
) -> ApplicationResult<SubjectId> {
    let database = &state.database;
    let PlanTopic {
        request,
        title,
        basis,
    } = topic;
    let researched_title = match basis {
        PlanBasis::Extension(_) => request,
        PlanBasis::New | PlanBasis::ContinuationOf(_) | PlanBasis::Revision(_) => title,
    };
    let research = research_curriculum(state, user_id, researched_title).await?;
    let prompt = build_plan_prompt(PlanContext {
        writing_instructions: &find_writing_instructions(database, user_id).await?,
        request: request.as_str(),
        wish: wish.as_str(),
        subject_title: title,
        basis: &basis,
        known_category_paths: &find_category_paths(database, user_id).await?,
        curriculum_passages: &research.passages,
    });
    let draft: PlanDraft = language_model.request_answer(prompt).await?;
    let new_plan = NewPlan {
        title,
        basis: &basis,
        wish,
        draft,
        research: &research,
    };
    save_plan(database, user_id, new_plan).await
}

fn require_space_for_chapters(chapters: &[Chapter]) -> ApplicationResult<()> {
    (chapters.len() < MAXIMUM_CHAPTERS)
        .then_some(())
        .ok_or(ApplicationError::InvalidInput(
            "This plan already has 50 chapters. Start a new plan instead",
        ))
}

async fn save_plan(
    database: &PgPool,
    user_id: UserId,
    new_plan: NewPlan<'_>,
) -> ApplicationResult<SubjectId> {
    let NewPlan {
        title,
        basis,
        wish,
        mut draft,
        research,
    } = new_plan;
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let subject =
        find_or_insert_subject(&mut transaction, user_id, title, &draft.subject_summary).await?;
    connect_suggesting_subjects(&mut transaction, user_id, &subject).await?;
    if subject.category_ids.is_empty() {
        classify_subject(&mut transaction, user_id, subject.id, &draft.classification).await?;
    }
    insert_or_update_learning_plan(&mut transaction, user_id, subject.id, wish, &draft.approach)
        .await?;
    if !matches!(basis, PlanBasis::Extension(_)) {
        remove_unopened_chapters(&mut transaction, user_id, subject.id).await?;
    }
    let current_chapters = find_chapters(&mut *transaction, user_id, subject.id).await?;
    require_space_for_chapters(&current_chapters)?;
    draft.keep_new_chapters(&current_chapters);
    if draft.chapters.is_empty() {
        return Err(ApplicationError::LanguageModelFailed(
            "The language model did not plan any new chapters".to_owned(),
        ));
    }
    append_chapters(&mut transaction, user_id, subject.id, &draft.chapters).await?;
    if let PlanBasis::ContinuationOf(earlier_subject_id) = *basis
        && !are_connected(&mut transaction, user_id, subject.id, earlier_subject_id).await?
    {
        let connection = SubjectConnection {
            from_subject_id: subject.id,
            to_subject_id: earlier_subject_id,
            kind: SubjectConnectionKind::Prerequisite,
        };
        insert_subject_connection(&mut transaction, user_id, &connection).await?;
    }
    for &source_id in &research.curriculum_ids {
        link_source_to_subject(
            &mut transaction,
            user_id,
            subject.id,
            source_id,
            SourcePurpose::Curriculum,
        )
        .await?;
    }
    transaction.commit().await?;
    Ok(subject.id)
}
