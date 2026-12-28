use axum::http::request::Parts;
use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{tool::Extension, wrapper::Parameters},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    accounts::user::UserId,
    exercises::exercise_draft::EXERCISE_INSTRUCTIONS,
    knowledge_graph::{
        classification::CLASSIFICATION_INSTRUCTIONS,
        subject::{SubjectId, SubjectTitle, find_subject_by_title},
    },
    learning::{
        inquiry::InquiryId,
        inquiry_history::find_previous_inquiries,
        lessons::lesson::Lesson,
        lessons::saved_lesson::{AnsweredQuestion, save_lesson},
        question::Question,
        question_attachments::QuestionAttachments,
        subject_details::load_subject_details,
    },
    overview::knowledge_overview::load_knowledge_overview,
    privacy::content_key::ContentKey,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
    sources::{
        passage::{PassageId, find_passages_by_ids, find_relevant_passages},
        source::find_sources_of_subject,
        source_creation::{SourceRequest, add_source_to_subject},
    },
};

const MAXIMUM_SEARCH_RESULTS: usize = 10;

const SAVING_INSTRUCTIONS: &str = "\
Save an explanation you gave the learner into their knowledge graph. Set parent_inquiry_id when the \
question continues an earlier one. Citations refer to positions in passage_ids, starting at 1, and \
their quotes must be copied word for word. Leave new_custom_tools empty, and \
video_would_help false. The name of a tool is function_plot with one to three expressions in x as \
inputs, matrix_multiplication with two matrices such as 1, 2; 3, 4, formula with an equation and \
then known values such as R = 8.314, or chemical_equation with one equation. Set taught_at_places of a related subject to [0] when this explanation \
itself teaches it, and leave it empty otherwise. The category of a practice card is its kind and \
group, such as Words > Food.";

#[derive(Clone)]
pub struct LearningTools {
    state: ApplicationState,
}

#[derive(Deserialize, JsonSchema)]
struct SubjectParameters {
    subject_id: SubjectId,
}

#[derive(Deserialize, JsonSchema)]
struct SearchParameters {
    subject_id: SubjectId,
    query: String,
}

#[derive(Deserialize, JsonSchema)]
struct SourceParameters {
    subject_id: SubjectId,
    source: SourceRequest,
}

#[derive(Deserialize, JsonSchema)]
struct LessonParameters {
    subject_title: String,
    question: String,
    parent_inquiry_id: Option<InquiryId>,
    passage_ids: Vec<PassageId>,
    lesson: Lesson,
}

#[derive(Serialize)]
struct SavedLessonReference {
    subject_id: SubjectId,
    inquiry_id: InquiryId,
}

#[tool_router]
impl LearningTools {
    pub fn new(state: ApplicationState) -> Self {
        Self { state }
    }

    #[tool(
        description = "List every subject in the learner's knowledge graph with its categories, \
        connections, progress and next review. Discovered subjects have not been explored yet, and \
        subjects taught elsewhere are part of a chapter or lesson of another subject."
    )]
    async fn show_knowledge_graph(
        &self,
        Extension(request): Extension<Parts>,
    ) -> Result<String, ErrorData> {
        let key = find_key(&request)?;
        let overview = load_knowledge_overview(&self.state.database, key.owner);
        let overview = key.while_unlocked(overview).await;
        describe_result(overview.map_err(ApplicationError::from))
    }

    #[tool(description = "Read everything the learner asked about one subject")]
    async fn read_subject(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SubjectParameters>,
    ) -> Result<String, ErrorData> {
        let key = find_key(&request)?;
        let subject_id = parameters.subject_id;
        let details = load_subject_details(&self.state.database, key.owner, subject_id);
        describe_result(key.while_unlocked(details).await)
    }

    #[tool(description = "Search the learner's saved sources of a subject for useful passages")]
    async fn search_sources(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SearchParameters>,
    ) -> Result<String, ErrorData> {
        let key = find_key(&request)?;
        let passages = self.find_passages(key.owner, &parameters);
        describe_result(key.while_unlocked(passages).await)
    }

    #[tool(description = "Save a public web page or a text as a source of a subject")]
    async fn add_source(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SourceParameters>,
    ) -> Result<String, ErrorData> {
        let key = find_key(&request)?;
        let SourceParameters { subject_id, source } = parameters;
        let addition = add_source_to_subject(&self.state, key.owner, subject_id, source);
        describe_result(key.while_unlocked(addition).await)
    }

    #[tool(
        description = describe_lesson_saving()
    )]
    async fn save_lesson(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(mut parameters): Parameters<LessonParameters>,
    ) -> Result<String, ErrorData> {
        let key = find_key(&request)?;
        parameters.lesson.new_custom_tools.clear();
        let saving = self.store_lesson(key.owner, &parameters);
        describe_result(key.while_unlocked(saving).await)
    }
}

fn describe_lesson_saving() -> String {
    format!("{SAVING_INSTRUCTIONS}\n\n{CLASSIFICATION_INSTRUCTIONS}\n\n{EXERCISE_INSTRUCTIONS}")
}

impl LearningTools {
    async fn find_passages(
        &self,
        user_id: UserId,
        parameters: &SearchParameters,
    ) -> ApplicationResult<impl Serialize> {
        let database = &self.state.database;
        let source_ids: Vec<_> = find_sources_of_subject(database, user_id, parameters.subject_id)
            .await?
            .into_iter()
            .map(|source| source.id)
            .collect();
        let query = &parameters.query;
        let maximum_count = MAXIMUM_SEARCH_RESULTS;
        Ok(find_relevant_passages(database, user_id, &source_ids, query, maximum_count).await?)
    }

    async fn store_lesson(
        &self,
        user_id: UserId,
        parameters: &LessonParameters,
    ) -> ApplicationResult<SavedLessonReference> {
        let database = &self.state.database;
        let subject_title = SubjectTitle::parse(&parameters.subject_title)?;
        let question = Question::parse(&parameters.question)?;
        if parameters.parent_inquiry_id.is_some() {
            let subject = find_subject_by_title(database, user_id, &subject_title)
                .await?
                .ok_or(ApplicationError::NotFound)?;
            let parent_inquiry_id = parameters.parent_inquiry_id;
            find_previous_inquiries(database, user_id, subject.id, parent_inquiry_id).await?;
        }
        let passages = find_passages_by_ids(database, user_id, &parameters.passage_ids).await?;
        if passages.len() != parameters.passage_ids.len() {
            return Err(ApplicationError::InvalidInput(
                "Use passage ids that search_sources returned, each once",
            ));
        }
        let answered_question = AnsweredQuestion {
            subject_title: &subject_title,
            question: &question,
            placement: parameters.parent_inquiry_id.into(),
            passages: &passages,
            lesson: &parameters.lesson,
            known_places: &[],
            attachments: &QuestionAttachments::default(),
        };
        let saved_lesson = save_lesson(database, user_id, answered_question).await?;
        Ok(SavedLessonReference {
            subject_id: saved_lesson.subject_id,
            inquiry_id: saved_lesson.inquiry_id,
        })
    }
}

#[tool_handler]
impl ServerHandler for LearningTools {}

fn find_key(request: &Parts) -> Result<ContentKey, ErrorData> {
    request
        .extensions
        .get()
        .cloned()
        .ok_or_else(|| ErrorData::internal_error("The user is unknown", None))
}

fn describe_result(result: ApplicationResult<impl Serialize>) -> Result<String, ErrorData> {
    let value = result.map_err(ErrorData::from)?;
    serde_json::to_string(&value)
        .map_err(|error| ErrorData::internal_error(error.to_string(), None))
}

impl From<ApplicationError> for ErrorData {
    fn from(error: ApplicationError) -> Self {
        match error {
            ApplicationError::Database(_) | ApplicationError::Unexpected(_) => {
                tracing::error!(error = %error.describe_for_log(), "tool call failed");
                Self::internal_error(error.to_string(), None)
            }
            _ => Self::invalid_params(error.to_string(), None),
        }
    }
}
