use sqlx::PgPool;

use super::{
    chapter::replace_unopened_chapters,
    learning_plan::{
        LearningPlan, LearningWish, find_learning_plan, insert_or_update_learning_plan,
    },
    plan_draft::{PlanContext, PlanDraft, build_plan_prompt},
};
use crate::{
    accounts::{language::find_writing_instructions, user::UserId},
    knowledge_graph::{
        category::find_category_paths,
        classification::classify_subject,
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
    current_plan: Option<LearningPlan>,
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
        current_plan: None,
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
        current_plan: find_learning_plan(database, user_id, subject_id).await?,
    };
    create_plan(state, user_id, &language_model, topic, wish).await?;
    Ok(())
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
        current_plan,
    } = topic;
    let research = research_curriculum(state, user_id, title).await?;
    let prompt = build_plan_prompt(PlanContext {
        writing_instructions: &find_writing_instructions(database, user_id).await?,
        request: request.as_str(),
        wish: wish.as_str(),
        subject_title: title,
        current_plan: current_plan.as_ref(),
        known_category_paths: &find_category_paths(database, user_id).await?,
        curriculum_passages: &research.passages,
    });
    let mut draft: PlanDraft = language_model.request_answer(prompt).await?;
    draft.keep_new_chapters(current_plan.as_ref());
    if draft.chapters.is_empty() {
        return Err(ApplicationError::LanguageModelFailed(
            "The language model did not plan any new chapters".to_owned(),
        ));
    }
    Ok(save_plan(database, user_id, title, wish, &draft, &research).await?)
}

async fn save_plan(
    database: &PgPool,
    user_id: UserId,
    title: &SubjectTitle,
    wish: &LearningWish,
    draft: &PlanDraft,
    research: &CurriculumResearch,
) -> sqlx::Result<SubjectId> {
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
    replace_unopened_chapters(&mut transaction, user_id, subject.id, &draft.chapters).await?;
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
