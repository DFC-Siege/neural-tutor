use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

const CLASSIFICATIONS_PATH: &str = "/api/subjects/classifications";

async fn learn_with(database: PgPool, answers: &[Value]) -> (TestClient, FakeLanguageModel) {
    let answers = answers.iter().map(Value::to_string).collect();
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    (client, language_model)
}

fn list_category_names(overview: &Value) -> Vec<&str> {
    let categories = overview["categories"].as_array().unwrap();
    overview["subjects"][0]["category_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            let category = categories.iter().find(|category| category["id"] == *id);
            category.unwrap()["name"].as_str().unwrap()
        })
        .collect()
}

#[sqlx::test]
async fn a_lesson_sorts_its_subject_into_several_categories(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["classification"] = json!({
        "category_paths": [
            ["Science", "Physics"],
            ["Mathematics", "Statistics"],
            ["Science", "Physics"],
            [],
            ["Science", "Chemistry"],
            ["Philosophy"],
        ],
        "scope": "broad",
    });
    let (mut client, _language_model) = learn_with(database, &[lesson]).await;
    client.introduce_entropy().await;
    let overview = client.get("/api/knowledge-overview").await.body;
    assert_eq!(
        list_category_names(&overview),
        ["Physics", "Statistics", "Chemistry"]
    );
    assert_eq!(overview["subjects"][0]["scope"], "broad");
}

#[sqlx::test]
async fn subjects_from_before_scopes_are_sorted_once(database: PgPool) {
    let sorted = json!({
        "subjects": [
            {
                "number": 1,
                "classification": {
                    "category_paths": [["Science", "Physics"], ["Mathematics"]],
                    "scope": "narrow",
                },
            },
            {
                "number": 9,
                "classification": { "category_paths": [["Nowhere"]], "scope": "narrow" },
            },
        ],
    });
    let (mut client, language_model) =
        learn_with(database.clone(), &[entropy_lesson(), sorted]).await;
    client.introduce_entropy().await;
    sqlx::query("UPDATE subjects SET scope = NULL")
        .execute(&database)
        .await
        .unwrap();

    let response = client
        .send(Method::POST, CLASSIFICATIONS_PATH, Value::Null)
        .await;
    assert_eq!(response.body, json!({ "sorted_count": 1 }));
    let request = language_model.received_requests()[1].to_string();
    assert!(request.contains("Current category: Science > Physics > Thermodynamics"));
    let overview = client.get("/api/knowledge-overview").await.body;
    assert_eq!(list_category_names(&overview), ["Physics", "Mathematics"]);
    assert_eq!(overview["subjects"][0]["scope"], "narrow");

    let response = client
        .send(Method::POST, CLASSIFICATIONS_PATH, Value::Null)
        .await;
    assert_eq!(response.body, json!({ "sorted_count": 0 }));
    assert_eq!(language_model.received_requests().len(), 2);
}
