use sqlx::PgPool;

use super::{
    chapter::replace_unopened_chapters,
    learning_plan::{LearningWish, find_learning_plan, insert_or_update_learning_plan},
    plan_draft::{PlanContext, PlanDraft, build_plan_prompt},
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::find_category_paths,
        subject::{SubjectId, SubjectTitle, find_or_insert_subject},
    },
    language_models::language_model::LanguageModel,
    learning::{
        requested_subject::{RequestedSubject, find_requested_subject},
        saved_lesson::{lock_knowledge_graph, save_category},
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

pub async fn plan_subject(
    state: &ApplicationState,
    user_id: UserId,
    request: &SubjectTitle,
    wish: &LearningWish,
) -> ApplicationResult<SubjectId> {
    let database = &state.database;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let RequestedSubject { title, subject } =
        find_requested_subject(database, user_id, &language_model, request).await?;
    let current_plan = match &subject {
        Some(subject) => find_learning_plan(database, user_id, subject.id).await?,
        None => None,
    };
    let research = research_curriculum(state, user_id, &title).await?;
    let prompt = build_plan_prompt(PlanContext {
        request: request.as_str(),
        wish: wish.as_str(),
        subject_title: &title,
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
    Ok(save_plan(database, user_id, &title, wish, &draft, &research).await?)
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
    if subject.category_id.is_none() {
        save_category(&mut transaction, user_id, subject.id, &draft.category_path).await?;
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
