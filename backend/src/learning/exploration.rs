use serde::Serialize;

use super::{
    inquiry::{Inquiry, InquiryId, InquiryPlacement},
    inquiry_history::{find_previous_inquiries, find_recent_questions},
    lessons::lesson::Lesson,
    lessons::saved_lesson::{AnsweredQuestion, SavedLesson, save_lesson},
    plan::{chapter::ChapterId, learning_plan::find_learning_plan, plan_position::PlanPosition},
    prompt::{LessonContext, build_lesson_prompt},
    question::Question,
    requested_subject::{RequestedSubject, find_requested_subject},
    tutor_instructions::find_tutor_instructions,
};
use crate::{
    accounts::{language::find_writing_instructions, user::UserId},
    custom_tools::catalog::find_catalog,
    knowledge_graph::{
        category::find_category_paths,
        subject::{
            Subject, SubjectId, SubjectTitle, find_recent_subject_titles, find_subject_by_id,
        },
    },
    language_models::{
        language_model::LanguageModel,
        model_purpose::{ModelPurpose, find_connection_id_for},
    },
    learning::{
        question_attachments::QuestionAttachments,
        question_file::{FileSearch, find_file_excerpts},
        question_image::find_question_images,
    },
    practice::practice_card::describe_cards_of_subject,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
    sources::{
        lookup::{LookupFocus, LookupTopic, gather_passages},
        passage::Passage,
    },
};

const MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT: i64 = 500;

struct LessonRequest<'a> {
    subject_title: &'a SubjectTitle,
    subject: Option<&'a Subject>,
    question: &'a Question,
    previous_inquiries: &'a [Inquiry],
    plan: Option<PlanPosition<'a>>,
    attachments: &'a QuestionAttachments,
}

#[derive(Serialize)]
pub struct TaughtChapter {
    video_would_help: bool,
}

struct PreparedLesson {
    lesson: Lesson,
    passages: Vec<Passage>,
}

pub async fn introduce_subject(
    state: &ApplicationState,
    user_id: UserId,
    requested_title: &SubjectTitle,
    attachments: &QuestionAttachments,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let RequestedSubject {
        title: subject_title,
        subject,
    } = find_requested_subject(
        database,
        user_id,
        &language_model,
        requested_title,
        attachments,
    )
    .await?;
    let request = LessonRequest {
        subject_title: &subject_title,
        subject: subject.as_ref(),
        question: &Question::from_request(requested_title, &subject_title),
        previous_inquiries: &[],
        plan: None,
        attachments,
    };
    let PreparedLesson { lesson, passages } =
        prepare_lesson(state, user_id, &language_model, request).await?;

    let canonical_title = match subject {
        Some(subject) => subject.title,
        None => SubjectTitle::parse(&lesson.subject_title).unwrap_or(subject_title),
    };
    let question = Question::from_request(requested_title, &canonical_title);
    let answered_question = AnsweredQuestion {
        subject_title: &canonical_title,
        question: &question,
        placement: InquiryPlacement::Introduction,
        passages: &passages,
        lesson: &lesson,
        attachments,
    };
    Ok(save_lesson(database, user_id, answered_question).await?)
}

pub async fn ask_about_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    question: &Question,
    parent_inquiry_id: Option<InquiryId>,
    attachments: &QuestionAttachments,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let previous_inquiries =
        find_previous_inquiries(database, user_id, subject_id, parent_inquiry_id).await?;
    let current_chapter_id = previous_inquiries
        .last()
        .and_then(|inquiry| inquiry.chapter_id);
    let plan = find_learning_plan(database, user_id, subject_id).await?;
    let current_chapter = plan
        .as_ref()
        .zip(current_chapter_id)
        .and_then(|(plan, chapter_id)| plan.find_chapter(chapter_id));
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question,
        previous_inquiries: &previous_inquiries,
        plan: plan
            .as_ref()
            .zip(current_chapter)
            .map(|(plan, chapter)| PlanPosition::QuestionInChapter { plan, chapter }),
        attachments,
    };
    let PreparedLesson { lesson, passages } =
        prepare_lesson(state, user_id, &language_model, request).await?;
    let answered_question = AnsweredQuestion {
        subject_title: &subject.title,
        question,
        placement: parent_inquiry_id.into(),
        passages: &passages,
        lesson: &lesson,
        attachments,
    };
    Ok(save_lesson(database, user_id, answered_question).await?)
}

pub async fn open_chapter(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: ChapterId,
) -> ApplicationResult<TaughtChapter> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let plan = find_learning_plan(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let chapter = plan
        .find_chapter(chapter_id)
        .ok_or(ApplicationError::NotFound)?;
    if chapter.has_lesson {
        return Ok(TaughtChapter {
            video_would_help: false,
        });
    }
    let earlier_questions = find_recent_questions(database, user_id, subject_id).await?;
    let question = Question::parse(&chapter.title)?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question: &question,
        previous_inquiries: &[],
        plan: Some(PlanPosition::ChapterLesson {
            plan: &plan,
            chapter,
            subject_summary: &subject.summary,
            earlier_questions: &earlier_questions,
        }),
        attachments: &QuestionAttachments::default(),
    };
    let PreparedLesson { lesson, passages } =
        prepare_lesson(state, user_id, &language_model, request).await?;
    let answered_question = AnsweredQuestion {
        subject_title: &subject.title,
        question: &question,
        placement: InquiryPlacement::Chapter(chapter_id),
        passages: &passages,
        lesson: &lesson,
        attachments: &QuestionAttachments::default(),
    };
    let SavedLesson {
        video_would_help, ..
    } = save_lesson(database, user_id, answered_question).await?;
    Ok(TaughtChapter { video_would_help })
}

async fn prepare_lesson(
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
    Ok(PreparedLesson { lesson, passages })
}
