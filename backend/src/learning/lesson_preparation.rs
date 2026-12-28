use super::{
    inquiry::Inquiry,
    lessons::lesson::Lesson,
    plan::plan_position::PlanPosition,
    prompt::{LessonContext, build_lesson_prompt},
    question::Question,
    question_attachments::QuestionAttachments,
    question_file::{FileSearch, find_file_excerpts},
    question_image::find_question_images,
    related_subjects::{known_place::find_known_places, teaching_place::TeachingPlace},
    tutor_instructions::find_tutor_instructions,
};
use crate::{
    accounts::{language::find_writing_instructions, user::UserId},
    custom_tools::catalog::find_catalog,
    knowledge_graph::{
        category::find_category_paths,
        subject::{Subject, SubjectTitle, find_recent_subject_titles},
    },
    language_models::{
        language_model::LanguageModel,
        model_purpose::{ModelPurpose, find_connection_id_for},
    },
    practice::practice_card::describe_cards_of_subject,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
    sources::{
        lookup::{LookupFocus, LookupTopic, gather_passages},
        passage::Passage,
    },
};

const MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT: i64 = 500;

pub struct LessonRequest<'a> {
    pub subject_title: &'a SubjectTitle,
    pub subject: Option<&'a Subject>,
    pub question: &'a Question,
    pub previous_inquiries: &'a [Inquiry],
    pub plan: Option<PlanPosition<'a>>,
    pub attachments: &'a QuestionAttachments,
}

pub struct PreparedLesson {
    pub lesson: Lesson,
    pub passages: Vec<Passage>,
    pub known_places: Vec<TeachingPlace>,
}

pub async fn prepare_lesson(
    state: &ApplicationState,
    user_id: UserId,
    language_model: &LanguageModel,
    request: LessonRequest<'_>,
) -> ApplicationResult<PreparedLesson> {
    let database = &state.database;
    let LessonRequest {
        subject_title,
        subject,
        question,
        previous_inquiries,
        plan,
        attachments,
    } = request;
    let previous_ids: Vec<_> = previous_inquiries
        .iter()
        .map(|inquiry| inquiry.id)
        .collect();
    let known_subject_titles =
        find_recent_subject_titles(database, user_id, MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT).await?;
    let known_places =
        find_known_places(database, user_id, subject.map(|subject| subject.id)).await?;
    let known_category_paths = find_category_paths(database, user_id).await?;
    let known_cards = match subject {
        Some(subject) => describe_cards_of_subject(database, user_id, subject.id).await?,
        None => Vec::new(),
    };
    let file_search = FileSearch {
        new_files: &attachments.files,
        previous_inquiry_ids: &previous_ids,
        query: &format!("{} {}", subject_title.as_str(), question.as_str()),
        maximum_passages: language_model.maximum_file_passages(),
    };
    let mut file_excerpts = find_file_excerpts(database, user_id, file_search).await?;
    let topic = LookupTopic {
        title: subject_title,
        subject,
        question: question.as_str(),
        focus: match &plan {
            Some(PlanPosition::ChapterLesson { chapter, .. }) => {
                LookupFocus::Chapter(&chapter.title)
            }
            _ if !file_excerpts.passages.is_empty() => LookupFocus::AttachedFiles,
            Some(PlanPosition::QuestionInChapter { .. }) | None => LookupFocus::Subject,
        },
    };
    let mut other_passages = gather_passages(state, user_id, topic).await?;
    other_passages.retain(|passage| !file_excerpts.source_ids.contains(&passage.source_id));
    let mut passages = std::mem::take(&mut file_excerpts.passages);
    let file_passage_count = passages.len();
    passages.extend(other_passages);

    let tutor_instructions = find_tutor_instructions(database, user_id)
        .await?
        .into_text();
    let prompt = build_lesson_prompt(LessonContext {
        instructions: tutor_instructions,
        writing_instructions: &find_writing_instructions(database, user_id).await?,
        subject_title,
        question,
        previous_inquiries,
        plan,
        known_subject_titles: &known_subject_titles,
        known_places: &known_places,
        known_category_paths: &known_category_paths,
        known_cards: &known_cards,
        passages: &passages,
        file_excerpts: &file_excerpts,
        file_passage_count,
        earlier_images: find_question_images(database, user_id, &previous_ids).await?,
        attachments,
        custom_tools: &find_catalog(&mut *database.acquire().await?, user_id).await?,
        tool_builder: find_connection_id_for(database, user_id, ModelPurpose::ToolBuilding).await?,
    });
    let lesson = language_model.request_answer(prompt).await?;
    Ok(PreparedLesson {
        lesson,
        passages,
        known_places: known_places.iter().map(|known| known.place).collect(),
    })
}
