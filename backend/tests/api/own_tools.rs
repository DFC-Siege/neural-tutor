use axum::http::{Method, StatusCode};
use neural_tutor::custom_tools::builder::BuildingProgress;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    administration::log_in_administrator,
    custom_tools::{Learner, build, built_tool, learn_with_builder, lesson_with_new_tool},
    support::{
        fake_language_model::{FakeLanguageModel, entropy_lesson},
        test_client::TestClient,
    },
};

async fn show_own_tools(client: &mut TestClient) -> Value {
    client.get("/api/custom-tools").await.body["own_tools"].clone()
}

async fn learn_with_tool(database: &PgPool, later_answers: Vec<Value>) -> (Learner, String) {
    let mut answers = vec![lesson_with_new_tool(), built_tool("first()")];
    answers.extend(later_answers);
    let mut learner = learn_with_builder(database, answers).await;
    build(&learner.client).await;
    let tools = show_own_tools(&mut learner.client).await;
    let path = format!("/api/custom-tools/{}", tools[0]["id"].as_str().unwrap());
    (learner, path)
}

async fn request_change(client: &mut TestClient, tool_path: &str) -> StatusCode {
    let path = format!("{tool_path}/changes");
    let change = json!({ "request": "Make it blue" });
    client.send(Method::POST, &path, change).await.status
}

async fn offer(client: &mut TestClient, tool_path: &str) -> StatusCode {
    let path = format!("{tool_path}/offer");
    client.send(Method::PUT, &path, json!(null)).await.status
}

async fn review(administrator: &mut TestClient, decision: &str) -> StatusCode {
    let tools = administrator.get("/api/tools").await.body;
    let tool = &tools["waiting_tools"][0];
    let path = format!("/api/tools/{}/reviews", tool["id"].as_str().unwrap());
    let review = json!({ "version": tool["version"], "decision": decision });
    let response = administrator
        .send(Method::POST, &path, review.clone())
        .await;
    let repeated = administrator.send(Method::POST, &path, review).await;
    assert_eq!(repeated.status, StatusCode::UNPROCESSABLE_ENTITY);
    response.status
}

#[sqlx::test]
async fn a_learner_can_change_a_tool_and_put_it_back(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![built_tool("blue()")]).await;
    let tools = show_own_tools(&mut learner.client).await;
    assert_eq!(tools[0]["lesson_count"], 1);
    assert_eq!(tools[0]["tool"]["inputs"][0]["value"], "12");

    let status = request_change(&mut learner.client, &path).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(learner.show_tools().await[0]["tool"]["status"], "changing");
    let status = request_change(&mut learner.client, &path).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    build(&learner.client).await;
    let change_prompt = learner.language_model.received_requests()[2].to_string();
    assert!(change_prompt.contains("Make it blue"));
    assert!(change_prompt.contains("first()"));
    let changed_use = learner.show_tools().await[0].clone();
    assert_eq!(changed_use["tool"]["code"], "blue()");
    assert_eq!(changed_use["tool"]["inputs"][0]["value"], "31415");
    assert_eq!(changed_use["can_be_restored"], true);

    let restoration = format!("{path}/restoration");
    for expected_status in [StatusCode::NO_CONTENT, StatusCode::NOT_FOUND] {
        let response = learner
            .client
            .send(Method::POST, &restoration, json!(null))
            .await;
        assert_eq!(response.status, expected_status);
    }
    assert_eq!(learner.show_tools().await[0]["tool"]["code"], "first()");
}

#[sqlx::test]
async fn a_failed_change_keeps_the_tool(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![built_tool(" ")]).await;
    request_change(&mut learner.client, &path).await;
    learner.fail_three_times("changing").await;
    let tools = show_own_tools(&mut learner.client).await;
    assert_eq!(tools[0]["tool"]["code"], "first()");
    assert_eq!(tools[0]["failed_change"], "Make it blue");
}

#[sqlx::test]
async fn a_requested_change_can_be_cancelled(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![built_tool("blue()")]).await;
    request_change(&mut learner.client, &path).await;
    let changes_path = format!("{path}/changes");
    for expected_status in [StatusCode::NO_CONTENT, StatusCode::NOT_FOUND] {
        let response = learner
            .client
            .send(Method::DELETE, &changes_path, json!(null))
            .await;
        assert_eq!(response.status, expected_status);
    }
    assert_eq!(
        build(&learner.client).await,
        BuildingProgress::NothingToBuild
    );
    let tools = show_own_tools(&mut learner.client).await;
    assert_eq!(tools[0]["tool"]["code"], "first()");
    assert_eq!(tools[0]["failed_change"], json!(null));
}

#[sqlx::test]
async fn a_removed_original_cannot_be_replaced(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![built_tool("blue()")]).await;
    offer(&mut learner.client, &path).await;
    let mut administrator = log_in_administrator(&database).await;
    review(&mut administrator, "add_shared").await;
    request_change(&mut learner.client, &path).await;
    build(&learner.client).await;
    offer(&mut learner.client, &path).await;
    let shared_tools = administrator.get("/api/tools").await.body["shared_tools"].clone();
    let shared_path = format!(
        "/api/shared-tools/{}",
        shared_tools[0]["id"].as_str().unwrap()
    );
    administrator
        .send(Method::DELETE, &shared_path, json!(null))
        .await;
    let status = review(&mut administrator, "replace_original").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let tools = administrator.get("/api/tools").await.body;
    assert_eq!(tools["waiting_tools"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn only_the_owner_can_change_and_remove_a_tool(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![]).await;
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    assert_eq!(show_own_tools(&mut stranger).await, json!([]));
    let status = request_change(&mut stranger, &path).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let response = stranger.send(Method::DELETE, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    let response = learner
        .client
        .send(Method::DELETE, &path, json!(null))
        .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(learner.show_tools().await, json!([]));
}

#[sqlx::test]
async fn an_accepted_tool_is_copied_when_another_learner_uses_it(database: PgPool) {
    let (mut author, author_path) = learn_with_tool(&database, vec![built_tool("blue()")]).await;
    let mut administrator = log_in_administrator(&database).await;
    offer(&mut author.client, &author_path).await;
    let waiting = administrator.get("/api/tools").await.body["waiting_tools"].to_string();
    assert!(!waiting.contains("31415"));
    let status = review(&mut administrator, "add_shared").await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut lesson = entropy_lesson();
    lesson["reused_custom_tools"] =
        json!([{ "tool_name": "Particle box", "input_values": ["5"], "task": "Try five." }]);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut reader = TestClient::registered(database.clone(), "reader@example.com").await;
    reader
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = reader.introduce_entropy().await;
    let copies = show_own_tools(&mut reader).await;
    assert_eq!(copies[0]["tool"]["code"], "first()");
    assert_eq!(copies[0]["sharing"], "shared");

    request_change(&mut author.client, &author_path).await;
    build(&author.client).await;
    offer(&mut author.client, &author_path).await;
    let status = review(&mut administrator, "replace_original").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let overview = reader.get("/api/custom-tools").await.body;
    assert_eq!(overview["own_tools"][0]["tool"]["code"], "first()");
    assert_eq!(overview["shared_tools"][0]["code"], "blue()");
    assert_eq!(overview["addable_ids"], json!([]));

    let copy_path = format!("/api/custom-tools/{}", copies[0]["id"].as_str().unwrap());
    reader.send(Method::DELETE, &copy_path, json!(null)).await;
    let question = json!({ "question": "Why?" });
    let path = format!("/api/subjects/{subject_id}/inquiries");
    let response = reader.send(Method::POST, &path, question).await;
    assert_eq!(response.status, StatusCode::CREATED);
    assert_eq!(show_own_tools(&mut reader).await, json!([]));
    let shared_id = overview["shared_tools"][0]["id"].as_str().unwrap();
    let copies_path = format!("/api/shared-tools/{shared_id}/copies");
    for _ in 0..2 {
        let response = reader.send(Method::POST, &copies_path, json!(null)).await;
        assert_eq!(response.status, StatusCode::CREATED);
    }
    let copies = show_own_tools(&mut reader).await;
    assert_eq!(copies.as_array().unwrap().len(), 1);
    assert_eq!(copies[0]["tool"]["code"], "blue()");

    let shared_path = format!("/api/shared-tools/{shared_id}");
    administrator
        .send(Method::DELETE, &shared_path, json!(null))
        .await;
    let overview = reader.get("/api/custom-tools").await.body;
    assert_eq!(overview["shared_tools"], json!([]));
    assert_eq!(overview["own_tools"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn only_an_offered_tool_is_shown_to_administrators(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![]).await;
    assert_eq!(
        learner.client.get("/api/tools").await.status,
        StatusCode::NOT_FOUND
    );
    let mut visitor = TestClient::for_administration(database.clone());
    assert_eq!(
        visitor.get("/api/tools").await.status,
        StatusCode::UNAUTHORIZED
    );
    let mut stranger = TestClient::registered(database.clone(), "stranger@example.com").await;
    let offer_by_stranger = offer(&mut stranger, &path).await;
    assert_eq!(offer_by_stranger, StatusCode::NOT_FOUND);
    let mut administrator = log_in_administrator(&database).await;
    let nothing = json!({ "waiting_tools": [], "shared_tools": [] });
    assert_eq!(administrator.get("/api/tools").await.body, nothing);

    let status = offer(&mut learner.client, &path).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let tools = show_own_tools(&mut learner.client).await;
    assert_eq!(tools[0]["sharing"], "offered");
    let tools = administrator.get("/api/tools").await.body;
    assert_eq!(tools["waiting_tools"][0]["code"], "first()");
    let offer_path = format!("{path}/offer");
    stranger
        .send(Method::DELETE, &offer_path, json!(null))
        .await;
    assert_eq!(administrator.get("/api/tools").await.body, tools);
    learner
        .client
        .send(Method::DELETE, &offer_path, json!(null))
        .await;
    assert_eq!(administrator.get("/api/tools").await.body, nothing);

    offer(&mut learner.client, &path).await;
    review(&mut administrator, "keep_private").await;
    assert_eq!(administrator.get("/api/tools").await.body, nothing);
    let tools = show_own_tools(&mut learner.client).await;
    assert_eq!(tools[0]["sharing"], "private");
}

async fn save_progress(client: &mut TestClient, path: &str, progress: Value) -> StatusCode {
    let path = format!("{path}/progress");
    let body = json!({ "progress": progress });
    client.send(Method::PUT, &path, body).await.status
}

async fn start_over(client: &mut TestClient, path: &str) -> StatusCode {
    let path = format!("{path}/progress");
    client.send(Method::DELETE, &path, json!(null)).await.status
}

#[sqlx::test]
async fn progress_is_kept_for_each_lesson_and_survives_a_change(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![built_tool("blue()")]).await;
    let use_id = learner.show_tools().await[0]["id"].clone();
    let use_path = format!("/api/custom-tool-uses/{}", use_id.as_str().unwrap());
    let client = &mut learner.client;
    let progress = json!({ "row": 12, "ticked": ["cast on"] });
    let status = save_progress(client, &use_path, progress.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let status = save_progress(client, &path, json!(3)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    for unusable in [json!("x".repeat(50_001)), json!("\0")] {
        let status = save_progress(client, &use_path, unusable).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    request_change(client, &path).await;
    build(client).await;
    let tool_uses = client.get(&format!("{path}/uses")).await.body;
    assert_eq!(tool_uses[0]["tool"]["code"], "blue()");
    assert_eq!(tool_uses[0]["progress"], progress);
    assert!(tool_uses[0]["progress_saved_at"].is_string());
    assert_eq!(show_own_tools(client).await[0]["progress"], 3);

    start_over(client, &use_path).await;
    assert_eq!(learner.show_tools().await[0]["progress"], json!(null));
}

#[sqlx::test]
async fn progress_belongs_to_one_learner(database: PgPool) {
    let (mut learner, path) = learn_with_tool(&database, vec![]).await;
    let use_id = learner.show_tools().await[0]["id"].clone();
    let use_path = format!("/api/custom-tool-uses/{}", use_id.as_str().unwrap());
    save_progress(&mut learner.client, &path, json!("my secret hat")).await;
    let mut stranger = TestClient::registered(database.clone(), "stranger@example.com").await;
    for path in [&path, &use_path] {
        let status = save_progress(&mut stranger, path, json!(1)).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let status = start_over(&mut stranger, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    let tool_uses = stranger.get(&format!("{path}/uses")).await;
    assert_eq!(tool_uses.body, json!([]));

    offer(&mut learner.client, &path).await;
    let mut administrator = log_in_administrator(&database).await;
    review(&mut administrator, "add_shared").await;
    let tools = administrator.get("/api/tools").await.body.to_string();
    assert!(!tools.contains("my secret hat"));
}

#[sqlx::test]
async fn starting_over_gives_a_failed_tool_another_chance(database: PgPool) {
    let (mut learner, _) = learn_with_tool(&database, vec![]).await;
    let use_id = learner.show_tools().await[0]["id"].clone();
    let use_path = format!("/api/custom-tool-uses/{}", use_id.as_str().unwrap());
    sqlx::raw_sql("UPDATE custom_tool_uses SET has_failed = true")
        .execute(&database)
        .await
        .unwrap();
    assert_eq!(learner.show_tools().await[0]["tool"]["status"], "broken");
    save_progress(&mut learner.client, &use_path, json!(null)).await;
    assert_eq!(learner.show_tools().await[0]["tool"]["status"], "broken");
    start_over(&mut learner.client, &use_path).await;
    assert_eq!(learner.show_tools().await[0]["tool"]["status"], "usable");
}

#[sqlx::test]
async fn a_learner_can_make_a_tool_without_a_lesson(database: PgPool) {
    let answers = vec![entropy_lesson(), built_tool("return 1")];
    let mut learner = learn_with_builder(&database, answers).await;
    let client = &mut learner.client;
    let request = json!({ "purpose": " A row counter " });
    let response = client
        .send(Method::POST, "/api/custom-tools", request)
        .await;
    assert_eq!(response.status, StatusCode::CREATED);
    assert_eq!(build(client).await, BuildingProgress::ToolAttempted);
    let own_tool = show_own_tools(client).await[0].clone();
    assert_eq!(own_tool["purpose"], "A row counter");
    assert_eq!(own_tool["tool"]["status"], "usable");
    assert_eq!(own_tool["lesson_count"], 0);

    let empty = json!({ "purpose": " " });
    let response = client.send(Method::POST, "/api/custom-tools", empty).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let request = json!({ "purpose": "A row counter" });
    let response = stranger
        .send(Method::POST, "/api/custom-tools", request)
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}
