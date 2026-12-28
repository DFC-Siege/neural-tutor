use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

async fn start_quiz(database: PgPool) -> (TestClient, String, Value) {
    let quiz = json!({
        "exercises": [
            {
                "kind": "open",
                "question": "Why does entropy grow?",
                "other_texts": [],
                "explanation": "Mixing is likely.",
                "answers": ["Mixed arrangements are more numerous."],
                "unit": "",
            },
            {
                "kind": "multiple_choice",
                "question": "What does entropy count?",
                "other_texts": ["Heat", "Atoms"],
                "explanation": "It counts arrangements.",
                "answers": ["Arrangements"],
                "unit": "",
            },
            {
                "kind": "short_answer",
                "question": "Which unit does entropy have?",
                "other_texts": [],
                "explanation": "It is energy per temperature.",
                "answers": ["J/K", "joule per kelvin"],
                "unit": "",
            },
            {
                "kind": "calculation",
                "question": "How much entropy do 600 J at 300 K add?",
                "other_texts": [],
                "explanation": "600 / 300 = 2",
                "answers": ["2.0"],
                "unit": "J/K",
            },
            {
                "kind": "ordering",
                "question": "Order these from low to high entropy.",
                "other_texts": [],
                "explanation": "Gases have the most arrangements.",
                "answers": ["Ice", "Water", "Steam"],
                "unit": "",
            },
            {
                "kind": "matching",
                "question": "Who did what?",
                "other_texts": ["Clausius", "Boltzmann"],
                "explanation": "Boltzmann came later.",
                "answers": ["Named entropy", "Counted arrangements"],
                "unit": "",
            },
        ],
    });
    let grades = json!({ "grades": [{ "verdict": "partly_correct", "feedback": "Almost." }] });
    let answers = [entropy_lesson(), quiz, grades].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    let path = format!("/api/subjects/{subject_id}/quizzes");
    let quiz = client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(quiz.status, StatusCode::OK, "{}", quiz.body);
    let unfinished_quiz = client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(quiz.body["id"], unfinished_quiz.body["id"]);
    let answers_path = format!("/api/quizzes/{}/answers", quiz.body["id"].as_str().unwrap());
    (client, answers_path, quiz.body)
}

fn answer_correctly(quiz: &Value) -> Value {
    let options = quiz["questions"][0]["options"].as_array().unwrap();
    let selected_option = options
        .iter()
        .position(|option| option == "Arrangements")
        .unwrap();
    json!({ "answers": [
        { "kind": "multiple_choice", "selected_option": selected_option },
        { "kind": "short_answer", "answer": "J / K" },
        { "kind": "matching", "matches": ["Named entropy", "Counted arrangements"] },
        { "kind": "ordering", "items": ["Ice", "Water", "Steam"] },
        { "kind": "calculation", "value": 2.01 },
        { "kind": "open", "answer": "There are more of them" },
    ]})
}

#[sqlx::test]
async fn completing_a_quiz_updates_mastery_once(database: PgPool) {
    let (mut client, answers_path, quiz) = start_quiz(database).await;
    assert!(!quiz.to_string().contains("correct_option"));
    for solution in ["more numerous", "joule per kelvin", "600 / 300"] {
        assert!(!quiz.to_string().contains(solution));
    }

    let answers = answer_correctly(&quiz);
    let result = client
        .send(Method::POST, &answers_path, answers.clone())
        .await;
    assert_eq!(result.status, StatusCode::OK, "{}", result.body);
    let grades = result.body["grades"].as_array().unwrap();
    let verdicts: Vec<&Value> = grades.iter().map(|grade| &grade["verdict"]).collect();
    let correct = "correct";
    assert_eq!(
        verdicts,
        [
            correct,
            correct,
            correct,
            correct,
            correct,
            "partly_correct"
        ]
    );
    assert_eq!(result.body["mastery"]["level"], "learning");

    let repeated = client.send(Method::POST, &answers_path, answers).await;
    assert_eq!(repeated.status, StatusCode::UNPROCESSABLE_ENTITY);
    let overview = client.get("/api/knowledge-overview").await.body;
    assert_eq!(
        overview["subjects"][0]["progress"]["mastery"]["level"],
        "learning"
    );
}

#[sqlx::test]
async fn incomplete_answers_and_strangers_are_rejected(database: PgPool) {
    let (mut client, answers_path, quiz) = start_quiz(database.clone()).await;
    let incomplete = json!({ "answers": [{ "kind": "open", "answer": "?" }] });
    let response = client.send(Method::POST, &answers_path, incomplete).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let answers = answer_correctly(&quiz);
    let response = stranger.send(Method::POST, &answers_path, answers).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn answers_and_results_of_a_quiz_are_kept(database: PgPool) {
    let (mut client, answers_path, quiz) = start_quiz(database.clone()).await;
    let subjects = client.get("/api/knowledge-overview").await.body;
    let subject_id = subjects["subjects"][0]["id"].as_str().unwrap();
    let quizzes_path = format!("/api/subjects/{subject_id}/quizzes");
    let overview = client.get(&quizzes_path).await.body;
    assert_eq!(overview["unfinished"]["id"], quiz["id"]);
    assert_eq!(overview["unfinished"]["answers"], Value::Null);

    let unfinished = json!({ "answers": [
        null, { "kind": "short_answer", "answer": "J" }, null, null, null, null,
    ]});
    let mut stranger = TestClient::registered(database.clone(), "stranger@example.com").await;
    let response = stranger
        .send(Method::PUT, &answers_path, unfinished.clone())
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    let too_few = json!({ "answers": [null] });
    let response = client.send(Method::PUT, &answers_path, too_few).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let response = client
        .send(Method::PUT, &answers_path, unfinished.clone())
        .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let overview = client.get(&quizzes_path).await.body;
    assert_eq!(overview["unfinished"]["answers"], unfinished["answers"]);
    assert_eq!(overview["completed"], json!([]));

    let answers = answer_correctly(&quiz);
    let result = client
        .send(Method::POST, &answers_path, answers.clone())
        .await;
    client.send(Method::PUT, &answers_path, unfinished).await;
    let overview = client.get(&quizzes_path).await.body;
    assert_eq!(overview["unfinished"], Value::Null);
    assert_eq!(overview["completed"][0]["answers"], answers["answers"]);
    assert_eq!(overview["completed"][0]["grades"], result.body["grades"]);
    sqlx::query("UPDATE quizzes SET answers = NULL")
        .execute(&database)
        .await
        .unwrap();
    let older_quiz = client.get(&quizzes_path).await.body["completed"][0].clone();
    assert_eq!(older_quiz["answers"], Value::Null);
    assert_eq!(older_quiz["grades"], result.body["grades"]);
    assert_eq!(
        stranger.get(&quizzes_path).await.body,
        json!({ "unfinished": null, "completed": [] })
    );
}
