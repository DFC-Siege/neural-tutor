use axum::http::{Method, StatusCode};
use neural_tutor::custom_tools::builder::{BuildingProgress, build_next_tool};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

pub struct Learner {
    pub client: TestClient,
    pub language_model: FakeLanguageModel,
    connection_id: String,
    pub tools_path: String,
}

pub fn lesson_with_new_tool() -> Value {
    let mut lesson = entropy_lesson();
    lesson["new_custom_tools"] = json!([{
        "purpose": "Show particles spreading in a box.",
        "inputs": [{ "name": "count", "description": "A whole number", "value": "31415" }],
        "task": "Press start.",
    }]);
    lesson
}

pub fn built_tool(code: &str) -> Value {
    json!({
        "name": "Particle box",
        "description": "Shows spreading.",
        "code": code,
        "example_values": ["12"],
    })
}

async fn choose_builder(client: &mut TestClient, connection_id: &str) {
    let path = format!("/api/language-models/{connection_id}/purposes/tool_building");
    let response = client.send(Method::PUT, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
}

pub async fn learn_with_builder(database: &PgPool, answers: Vec<Value>) -> Learner {
    let answers = answers.iter().map(Value::to_string).collect();
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    let connection_id = client
        .connect_language_model(&language_model.base_url)
        .await;
    choose_builder(&mut client, &connection_id).await;
    let subject_id = client.introduce_entropy().await;
    Learner {
        client,
        language_model,
        connection_id,
        tools_path: format!("/api/subjects/{subject_id}/custom-tools"),
    }
}

pub async fn build(learner: &TestClient) -> BuildingProgress {
    build_next_tool(&learner.state).await.unwrap()
}

impl Learner {
    pub async fn show_tools(&mut self) -> Value {
        self.client.get(&self.tools_path).await.body
    }

    pub async fn ask_why(&mut self) {
        let path = self.tools_path.replace("custom-tools", "inquiries");
        let question = json!({ "question": "Why?" });
        let response = self.client.send(Method::POST, &path, question).await;
        assert_eq!(response.status, StatusCode::CREATED);
    }

    pub async fn fail_three_times(&mut self, status: &str) {
        for _ in 0..3 {
            assert_eq!(self.show_tools().await[0]["tool"]["status"], status);
            assert_eq!(build(&self.client).await, BuildingProgress::ToolAttempted);
            assert_eq!(build(&self.client).await, BuildingProgress::NothingToBuild);
            choose_builder(&mut self.client, &self.connection_id).await;
        }
        assert_eq!(build(&self.client).await, BuildingProgress::NothingToBuild);
    }

    pub async fn report_crash(&mut self, version: i32) {
        let use_id = self.show_tools().await[0]["id"].clone();
        let path = format!("/api/custom-tool-uses/{}/crashes", use_id.as_str().unwrap());
        let report = json!({ "version": version, "message": "x is not defined" });
        let response = self.client.send(Method::POST, &path, report).await;
        assert_eq!(response.status, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test]
async fn a_new_tool_is_built_and_offered_to_later_lessons(database: PgPool) {
    let mut later_lesson = entropy_lesson();
    later_lesson["reused_custom_tools"] = json!([
        { "tool_name": "Particle box", "input_values": [], "task": "Too few inputs." },
        { "tool_name": "Unknown", "input_values": ["5"], "task": "No such tool." },
        { "tool_name": "Particle box", "input_values": ["5"], "task": "Try five." },
    ]);
    let answers = vec![lesson_with_new_tool(), built_tool("draw()"), later_lesson];
    let mut learner = learn_with_builder(&database, answers).await;
    assert_eq!(
        learner.show_tools().await[0]["tool"],
        json!({ "status": "requested" })
    );

    assert_eq!(
        build(&learner.client).await,
        BuildingProgress::ToolAttempted
    );
    assert_eq!(
        build(&learner.client).await,
        BuildingProgress::NothingToBuild
    );
    let building_request = learner.language_model.received_requests()[1].to_string();
    assert!(building_request.contains("Show particles spreading in a box."));
    assert!(!building_request.contains("31415"));

    learner.ask_why().await;
    let tools = learner.show_tools().await;
    assert_eq!(
        tools[0]["tool"],
        json!({
            "status": "usable",
            "version": 2,
            "name": "Particle box",
            "code": "draw()",
            "inputs": [{ "name": "count", "value": "31415" }],
        })
    );
    assert_eq!(tools.as_array().unwrap().len(), 2);
    assert_eq!(tools[1]["tool"]["name"], "Particle box");
    assert_eq!(tools[1]["tool"]["inputs"][0]["value"], "5");
    let lesson_request = learner.language_model.received_requests()[2].to_string();
    assert!(lesson_request.contains("Particle box: Shows spreading."));

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    assert_eq!(stranger.get(&learner.tools_path).await.body, json!([]));
    let path = format!(
        "/api/custom-tool-uses/{}/crashes",
        tools[0]["id"].as_str().unwrap()
    );
    let report = json!({ "version": 2, "message": "broken" });
    stranger.send(Method::POST, &path, report).await;
    assert_eq!(learner.show_tools().await, tools);
}

#[sqlx::test]
async fn a_repaired_tool_that_fails_only_stops_in_that_lesson(database: PgPool) {
    let mut later_lesson = entropy_lesson();
    later_lesson["reused_custom_tools"] =
        json!([{ "tool_name": "Particle box", "input_values": ["5"], "task": "Try five." }]);
    let answers = vec![
        lesson_with_new_tool(),
        built_tool("wrong()"),
        later_lesson.clone(),
        built_tool("right()"),
        later_lesson,
    ];
    let mut learner = learn_with_builder(&database, answers).await;
    build(&learner.client).await;
    learner.ask_why().await;
    learner.report_crash(2).await;
    for tool_use in learner.show_tools().await.as_array().unwrap() {
        assert_eq!(tool_use["tool"]["status"], "crashed");
    }

    build(&learner.client).await;
    let repair_request = learner.language_model.received_requests()[3].to_string();
    assert!(repair_request.contains("wrong()"));
    assert!(repair_request.contains("x is not defined"));
    learner.report_crash(2).await;
    let tool = learner.show_tools().await[0]["tool"].clone();
    assert_eq!(tool["version"], 3);
    assert_eq!(tool["code"], "right()");

    learner.report_crash(3).await;
    learner.ask_why().await;
    let tools = learner.show_tools().await;
    assert_eq!(tools.as_array().unwrap().len(), 2);
    assert_eq!(tools[0]["tool"]["status"], "broken");
    assert_eq!(tools[1]["tool"]["status"], "usable");
    assert_eq!(
        build(&learner.client).await,
        BuildingProgress::NothingToBuild
    );
}

#[sqlx::test]
async fn building_pauses_after_a_failure_and_ends_after_three(database: PgPool) {
    let answers = vec![lesson_with_new_tool(), built_tool(" ")];
    let mut learner = learn_with_builder(&database, answers).await;
    learner.fail_three_times("requested").await;
    assert_eq!(learner.show_tools().await[0]["tool"]["status"], "broken");
}

#[sqlx::test]
async fn a_failed_repair_keeps_the_code_for_other_lessons(database: PgPool) {
    let answers = vec![
        lesson_with_new_tool(),
        built_tool("mostly_right()"),
        built_tool(" "),
    ];
    let mut learner = learn_with_builder(&database, answers).await;
    build(&learner.client).await;
    learner.report_crash(2).await;
    learner.fail_three_times("crashed").await;
    let tool = learner.show_tools().await[0]["tool"].clone();
    assert_eq!(tool["status"], "usable");
    assert_eq!(tool["code"], "mostly_right()");
}

#[sqlx::test]
async fn tools_with_the_same_name_can_be_told_apart(database: PgPool) {
    let answers = vec![
        lesson_with_new_tool(),
        built_tool("first()"),
        lesson_with_new_tool(),
        built_tool("second()"),
    ];
    let mut learner = learn_with_builder(&database, answers).await;
    build(&learner.client).await;
    learner.ask_why().await;
    build(&learner.client).await;
    let tools = learner.show_tools().await;
    assert_eq!(tools[0]["tool"]["name"], "Particle box");
    assert_eq!(tools[1]["tool"]["name"], "Particle box 2");
}

#[sqlx::test]
async fn a_requested_tool_waits_when_the_builder_is_removed(database: PgPool) {
    let mut learner = learn_with_builder(&database, vec![lesson_with_new_tool()]).await;
    let path = "/api/language-model-purposes/tool_building";
    learner.client.send(Method::DELETE, path, json!(null)).await;
    assert_eq!(
        build(&learner.client).await,
        BuildingProgress::NothingToBuild
    );
    let tools = learner.show_tools().await;
    assert_eq!(tools[0]["tool"]["status"], "waiting_for_model");
}

#[sqlx::test]
async fn no_tool_is_requested_without_a_builder(database: PgPool) {
    let language_model = FakeLanguageModel::answering(lesson_with_new_tool().to_string()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    let path = format!("/api/subjects/{subject_id}/custom-tools");
    assert_eq!(client.get(&path).await.body, json!([]));
}
