use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

async fn start_quiz(database: PgPool) -> (TestClient, String, Value) {
    let quiz = json!({
        "multiple_choice_questions": [{
            "question": "What does entropy count?",
            "correct_option": "Arrangements",
            "wrong_options": ["Heat", "Atoms"],
            "explanation": "It counts arrangements.",
        }],
        "short_answer_questions": [{
            "question": "Which unit does entropy have?",
            "accepted_answers": ["J/K", "joule per kelvin"],
            "explanation": "It is energy per temperature.",
        }],
        "calculations": [{
            "question": "How much entropy do 600 J at 300 K add?",
            "solution": "600 / 300 = 2",
            "correct_value": 2.0,
            "unit": "J/K",
        }],
        "orderings": [{
            "question": "Order these from low to high entropy.",
            "ordered_items": ["Ice", "Water", "Steam"],
            "explanation": "Gases have the most arrangements.",
        }],
        "matchings": [{
            "question": "Who did what?",
            "pairs": [
                { "item": "Clausius", "matching": "Named entropy" },
                { "item": "Boltzmann", "matching": "Counted arrangements" },
            ],
            "explanation": "Boltzmann came later.",
        }],
        "open_questions": [{
            "question": "Why does entropy grow?",
            "expected_answer": "Mixed arrangements are more numerous.",
        }],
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
        { "kind": "short_answer", "answer": "j / k" },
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
