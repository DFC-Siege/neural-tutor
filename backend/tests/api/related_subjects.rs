use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

const SUGGEST_UNOPENED_SUBJECTS: &str =
    include_str!("../../migrations/0038_suggest_unopened_subjects.sql");

fn lesson_teaching(taught_at_places: &[usize]) -> Value {
    let mut lesson = entropy_lesson();
    lesson["related_subjects"][0]["taught_at_places"] = json!(taught_at_places);
    lesson
}

fn plan() -> Value {
    json!({
        "approach": "From everyday mixing to counting.",
        "chapters": [{ "title": "Chance", "goal": "Explain chance." }],
        "subject_summary": "Entropy is about arrangements.",
        "category_path": ["Science", "Physics"],
    })
}

async fn learn_with(database: PgPool, answers: &[Value]) -> (TestClient, FakeLanguageModel) {
    let answers = answers.iter().map(Value::to_string).collect();
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    (client, language_model)
}

async fn find_subject(client: &mut TestClient, title: &str) -> Option<Value> {
    let overview = client.get("/api/knowledge-overview").await.body;
    let subjects = overview["subjects"].as_array().unwrap();
    subjects
        .iter()
        .find(|subject| subject["title"] == title)
        .cloned()
}

async fn load_suggestions(client: &mut TestClient, subject_id: &str) -> Value {
    let subject = client.get(&format!("/api/subjects/{subject_id}")).await;
    subject.body["suggestions"].clone()
}

async fn plan_entropy(client: &mut TestClient) -> String {
    let request = json!({ "title": "Entropy", "wish": "" });
    let response = client
        .send(Method::POST, "/api/learning-plans", request)
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    response.body["subject_id"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn a_new_concept_stays_a_suggestion_until_it_is_opened(database: PgPool) {
    let (mut client, _language_model) = learn_with(database, &[entropy_lesson()]).await;
    let entropy_id = client.introduce_entropy().await;
    assert!(find_subject(&mut client, "Probability").await.is_none());
    let suggestions = load_suggestions(&mut client, &entropy_id).await;
    assert_eq!(suggestions[0]["title"], "Probability");
    assert_eq!(suggestions[0]["kind"], "explained_by");

    let probability_id = client.open_suggestion(&entropy_id).await;
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(probability["id"], probability_id);
    assert_eq!(probability["progress"], json!({ "status": "discovered" }));
    assert_eq!(load_suggestions(&mut client, &entropy_id).await, json!([]));
    let overview = client.get("/api/knowledge-overview").await.body;
    assert_eq!(overview["connections"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn a_suggestion_belongs_to_one_learner(database: PgPool) {
    let (mut client, _language_model) = learn_with(database.clone(), &[entropy_lesson()]).await;
    let entropy_id = client.introduce_entropy().await;
    let suggestions = load_suggestions(&mut client, &entropy_id).await;
    let suggestion_id = suggestions[0]["id"].as_str().unwrap();
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let path = format!("/api/subject-suggestions/{suggestion_id}/subject");
    let response = stranger.send(Method::POST, &path, Value::Null).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn a_concept_that_the_lesson_teaches_refers_to_that_lesson(database: PgPool) {
    let (mut client, language_model) = learn_with(database, &[lesson_teaching(&[0])]).await;
    let entropy_id = client.introduce_entropy().await;
    let entropy = client.get(&format!("/api/subjects/{entropy_id}")).await;
    let place = json!({
        "kind": "lesson",
        "subject_id": entropy_id,
        "chapter_id": null,
        "inquiry_id": entropy.body["inquiries"][0]["id"],
    });
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(
        probability["progress"],
        json!({ "status": "taught_elsewhere", "place": place })
    );

    let request = json!({ "title": "Probability" });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    assert_eq!(response.body["subject_id"], probability["id"]);
    assert_eq!(response.body["new_lesson"], Value::Null);
    assert_eq!(language_model.received_requests().len(), 1);

    let request = json!({ "title": "Probability", "approach": "teach_separately" });
    client.send(Method::POST, "/api/subjects", request).await;
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(probability["progress"]["status"], "explored");
}

#[sqlx::test]
async fn a_concept_can_refer_to_a_chapter_that_is_not_opened_yet(database: PgPool) {
    let answers = [plan(), lesson_teaching(&[1])];
    let (mut client, language_model) = learn_with(database, &answers).await;
    let entropy_id = plan_entropy(&mut client).await;
    client.introduce_entropy().await;
    let request = language_model.received_requests()[1].to_string();
    assert!(request.contains("1. Entropy, chapter: Chance"));
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    let place = &probability["progress"]["place"];
    assert_eq!(place["kind"], "chapter");
    assert_eq!(place["subject_id"], entropy_id);

    let path = format!("/api/subjects/{entropy_id}");
    client.send(Method::DELETE, &path, Value::Null).await;
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(probability["progress"], json!({ "status": "discovered" }));
}

#[sqlx::test]
async fn an_unknown_place_leaves_a_suggestion(database: PgPool) {
    let (mut client, _language_model) = learn_with(database, &[lesson_teaching(&[99])]).await;
    let entropy_id = client.introduce_entropy().await;
    assert!(find_subject(&mut client, "Probability").await.is_none());
    let suggestions = load_suggestions(&mut client, &entropy_id).await;
    assert_eq!(suggestions.as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn unopened_subjects_become_suggestions_that_can_be_matched(database: PgPool) {
    let matches = json!({ "matches": [
        { "suggestion_number": 1, "place_number": 1 },
        { "suggestion_number": 1, "place_number": 7 },
        { "suggestion_number": 0, "place_number": 1 },
    ] });
    let (mut client, _language_model) =
        learn_with(database.clone(), &[entropy_lesson(), matches]).await;
    let entropy_id = client.introduce_entropy().await;
    client.open_suggestion(&entropy_id).await;

    let mut transaction = database.begin().await.unwrap();
    sqlx::raw_sql(SUGGEST_UNOPENED_SUBJECTS)
        .execute(&mut *transaction)
        .await
        .unwrap();
    transaction.commit().await.unwrap();
    assert!(find_subject(&mut client, "Probability").await.is_none());
    assert!(find_subject(&mut client, "Entropy").await.is_some());
    let suggestions = load_suggestions(&mut client, &entropy_id).await;
    assert_eq!(suggestions[0]["title"], "Probability");
    assert_eq!(suggestions[0]["summary"], "How likely things are.");

    let path = "/api/subject-suggestions/matches";
    let response = client.send(Method::POST, path, Value::Null).await;
    assert_eq!(response.body, json!({ "matched_count": 1 }));
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(probability["progress"]["status"], "taught_elsewhere");
    assert_ne!(probability["category_id"], Value::Null);
}

#[sqlx::test]
async fn favorite_subjects_without_lessons_are_kept(database: PgPool) {
    let (mut client, _language_model) = learn_with(database.clone(), &[entropy_lesson()]).await;
    let entropy_id = client.introduce_entropy().await;
    let probability_id = client.open_suggestion(&entropy_id).await;
    let path = format!("/api/subjects/{probability_id}/favorite");
    let response = client.send(Method::PUT, &path, Value::Null).await;
    assert!(response.status.is_success(), "{}", response.status);

    let mut transaction = database.begin().await.unwrap();
    sqlx::raw_sql(SUGGEST_UNOPENED_SUBJECTS)
        .execute(&mut *transaction)
        .await
        .unwrap();
    transaction.commit().await.unwrap();
    assert!(find_subject(&mut client, "Probability").await.is_some());
}

#[sqlx::test]
async fn a_sentence_about_a_known_concept_opens_its_lesson(database: PgPool) {
    let mut lesson = lesson_teaching(&[0]);
    lesson["subject_title"] = json!("Thermodynamics");
    lesson["related_subjects"][0]["title"] = json!("Entropy");
    let (mut client, language_model) = learn_with(database, &[lesson]).await;
    let request = json!({ "title": "Thermodynamics" });
    client.send(Method::POST, "/api/subjects", request).await;
    let entropy = find_subject(&mut client, "Entropy").await.unwrap();

    let request = json!({ "title": "I want to learn about entropy" });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    let expected = json!({ "subject_id": entropy["id"], "new_lesson": null });
    assert_eq!(response.body, expected);
    assert_eq!(language_model.received_requests().len(), 1);
}

#[sqlx::test]
async fn a_removed_plan_keeps_the_references_to_its_lessons(database: PgPool) {
    let answers = [plan(), lesson_teaching(&[1]), lesson_teaching(&[])];
    let (mut client, _language_model) = learn_with(database, &answers).await;
    let entropy_id = plan_entropy(&mut client).await;
    client.introduce_entropy().await;
    let path = format!("/api/subjects/{entropy_id}");
    let chapter = client.get(&path).await.body["plan"]["chapters"][0].clone();
    let chapter_path = format!("{path}/chapters/{}/lesson", chapter["id"].as_str().unwrap());
    client.send(Method::POST, &chapter_path, Value::Null).await;

    let plan_path = format!("{path}/learning-plan");
    client.send(Method::DELETE, &plan_path, Value::Null).await;
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    let place = &probability["progress"]["place"];
    assert_eq!(place["kind"], "lesson");
    assert_eq!(place["subject_id"], entropy_id);
}

#[sqlx::test]
async fn an_unopened_subject_can_be_matched_too(database: PgPool) {
    let matches = json!({ "matches": [{ "suggestion_number": 1, "place_number": 1 }] });
    let (mut client, _language_model) = learn_with(database, &[entropy_lesson(), matches]).await;
    let entropy_id = client.introduce_entropy().await;
    client.open_suggestion(&entropy_id).await;
    let path = "/api/subject-suggestions/matches";
    let response = client.send(Method::POST, path, Value::Null).await;
    assert_eq!(response.body, json!({ "matched_count": 1 }));
    let probability = find_subject(&mut client, "Probability").await.unwrap();
    assert_eq!(probability["progress"]["status"], "taught_elsewhere");
}
