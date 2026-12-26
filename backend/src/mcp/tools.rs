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
    knowledge_graph::subject::{SubjectId, SubjectTitle, find_subject_by_title},
    learning::{
        inquiry::{InquiryId, Question, find_inquiry_chain},
        lesson::Lesson,
        routes::load_subject_details,
        saved_lesson::{AnsweredQuestion, save_lesson},
    },
    overview::knowledge_overview::load_knowledge_overview,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
    sources::{
        passage::{PassageId, find_passages_by_ids, find_relevant_passages},
        routes::{SourceRequest, add_source_to_subject},
        source::find_sources_of_subject,
    },
};

const MAXIMUM_SEARCH_RESULTS: i64 = 10;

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
        connections, progress and next review. Discovered subjects have not been explored yet."
    )]
    async fn show_knowledge_graph(
        &self,
        Extension(request): Extension<Parts>,
    ) -> Result<String, ErrorData> {
        let user_id = find_user_id(&request)?;
        let overview = load_knowledge_overview(&self.state.database, user_id).await;
        describe_result(overview.map_err(ApplicationError::from))
    }

    #[tool(description = "Read everything the learner asked about one subject")]
    async fn read_subject(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SubjectParameters>,
    ) -> Result<String, ErrorData> {
        let user_id = find_user_id(&request)?;
        let subject_id = parameters.subject_id;
        describe_result(load_subject_details(&self.state.database, user_id, subject_id).await)
    }

    #[tool(description = "Search the learner's saved sources of a subject for useful passages")]
    async fn search_sources(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SearchParameters>,
    ) -> Result<String, ErrorData> {
        let user_id = find_user_id(&request)?;
        describe_result(self.find_passages(user_id, &parameters).await)
    }

    #[tool(description = "Save a public web page or a text as a source of a subject")]
    async fn add_source(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<SourceParameters>,
    ) -> Result<String, ErrorData> {
        let user_id = find_user_id(&request)?;
        let SourceParameters { subject_id, source } = parameters;
        describe_result(add_source_to_subject(&self.state, user_id, subject_id, source).await)
    }

    #[tool(
        description = "Save an explanation you gave the learner into their knowledge graph. Set \
        parent_inquiry_id when the question continues an earlier one. Citations refer to positions \
        in passage_ids, starting at 1, and their quotes must be copied word for word."
    )]
    async fn save_lesson(
        &self,
        Extension(request): Extension<Parts>,
        Parameters(parameters): Parameters<LessonParameters>,
    ) -> Result<String, ErrorData> {
        let user_id = find_user_id(&request)?;
        describe_result(self.store_lesson(user_id, &parameters).await)
    }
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
        let subject_title = SubjectTitle::parse(&parameters.subject_title).ok_or(
            ApplicationError::InvalidInput("Use a subject title of 1 to 200 characters"),
        )?;
        let question = Question::parse(&parameters.question).ok_or(
            ApplicationError::InvalidInput("Use a question of 1 to 2000 characters"),
        )?;
        if let Some(inquiry_id) = parameters.parent_inquiry_id {
            let subject = find_subject_by_title(database, user_id, &subject_title)
                .await?
                .ok_or(ApplicationError::NotFound)?;
            let chain = find_inquiry_chain(database, user_id, subject.id, inquiry_id).await?;
            if chain.is_empty() {
                return Err(ApplicationError::NotFound);
            }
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
            parent_inquiry_id: parameters.parent_inquiry_id,
            passages: &passages,
            lesson: &parameters.lesson,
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

fn find_user_id(request: &Parts) -> Result<UserId, ErrorData> {
    request
        .extensions
        .get()
        .copied()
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
                tracing::error!(?error, "tool call failed");
                Self::internal_error(error.to_string(), None)
            }
            _ => Self::invalid_params(error.to_string(), None),
        }
    }
}
