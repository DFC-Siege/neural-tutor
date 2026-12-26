use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{fake_language_model::entropy_lesson, test_client::TestClient};

fn call_tool(name: &str, arguments: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments },
    })
}

#[sqlx::test]
async fn other_assistants_can_save_and_read_lessons(database: PgPool) {
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    let request = json!({ "name": "Assistant" });
    let response = client
        .send(Method::POST, "/api/access-tokens", request)
        .await;
    let token = response.body["token"].as_str().unwrap().to_owned();

    let arguments = json!({
        "subject_title": "Entropy",
        "question": "What is entropy?",
        "parent_inquiry_id": null,
        "passage_ids": [],
        "lesson": entropy_lesson(),
    });
    let response = client
        .call_mcp(&token, call_tool("save_lesson", arguments))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.body["result"]["content"][0]["text"].is_string());

    let response = client
        .call_mcp(&token, call_tool("show_knowledge_graph", json!({})))
        .await;
    let overview = response.body["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(overview.contains("Entropy") && overview.contains("Probability"));

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let request = json!({ "name": "Assistant" });
    let response = stranger
        .send(Method::POST, "/api/access-tokens", request)
        .await;
    let other_token = response.body["token"].as_str().unwrap().to_owned();
    let response = stranger
        .call_mcp(&other_token, call_tool("show_knowledge_graph", json!({})))
        .await;
    assert!(!response.body.to_string().contains("Entropy"));

    let tokens = client.get("/api/access-tokens").await.body;
    let token_path = format!("/api/access-tokens/{}", tokens[0]["id"].as_str().unwrap());
    client.send(Method::DELETE, &token_path, json!(null)).await;
    for token in [token.as_str(), "invalid"] {
        let response = client
            .call_mcp(token, call_tool("show_knowledge_graph", json!({})))
            .await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}
