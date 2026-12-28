use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

fn find_subject<'a>(overview: &'a Value, title: &str) -> &'a Value {
    overview["subjects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|subject| subject["title"] == title)
        .unwrap()
}

#[sqlx::test]
async fn introducing_a_subject_builds_the_graph(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    client.open_suggestion(&subject_id).await;

    let overview = client.get("/api/knowledge-overview").await.body;
    assert_eq!(overview["subjects"].as_array().unwrap().len(), 2);
    assert_eq!(
        find_subject(&overview, "Entropy")["progress"],
        json!({ "status": "explored", "inquiry_count": 1, "mastery": null })
    );
    assert_eq!(
        find_subject(&overview, "Probability")["progress"],
        json!({ "status": "discovered" })
    );
    assert_eq!(overview["connections"].as_array().unwrap().len(), 1);
    assert_eq!(overview["connections"][0]["kind"], "explained_by");

    let categories = overview["categories"].as_array().unwrap();
    let physics = categories
        .iter()
        .find(|category| category["name"] == "Physics")
        .unwrap();
    let science = categories
        .iter()
        .find(|category| category["name"] == "Science")
        .unwrap();
    assert_eq!(physics["parent_category_id"], science["id"]);
}

#[sqlx::test]
async fn introducing_a_known_subject_does_not_ask_again(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;

    let subject_id = client.introduce_entropy().await;
    let response = client
        .send(
            Method::POST,
            "/api/subjects",
            json!({ "title": " entropy " }),
        )
        .await;
    assert_eq!(response.body["subject_id"], subject_id);
    assert_eq!(language_model.received_requests().len(), 1);
}

#[sqlx::test]
async fn repeating_a_question_opens_the_lesson_that_answers_it(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    for (question, lesson_count) in [
        ("Explain to me how entropy works", 1),
        (" explain to me how entropy works? ", 1),
        ("Explain to me why entropy grows", 2),
    ] {
        let request = json!({ "title": question });
        let response = client.send(Method::POST, "/api/subjects", request).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        assert_eq!(language_model.received_requests().len(), lesson_count);
    }
}

#[sqlx::test]
async fn asking_why_continues_the_chain(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;

    let subject_id = client.introduce_entropy().await;
    let subject_path = format!("/api/subjects/{subject_id}");
    let first_inquiry_id = client.get(&subject_path).await.body["inquiries"][0]["id"].clone();

    let inquiry = json!({ "question": "Why is that?", "parent_inquiry_id": first_inquiry_id });
    let response = client
        .send(Method::POST, &format!("{subject_path}/inquiries"), inquiry)
        .await;
    assert_eq!(response.status, StatusCode::CREATED);

    let inquiries = client.get(&subject_path).await.body["inquiries"].clone();
    assert_eq!(inquiries[1]["parent_inquiry_id"], first_inquiry_id);
    assert_eq!(inquiries[1]["question"], "Why is that?");

    let requests = language_model.received_requests();
    let message = requests[1]["messages"][1]["content"].as_str().unwrap();
    assert!(message.contains("Entropy counts the possible arrangements."));
    assert!(message.contains("Science > Physics > Thermodynamics"));
}

#[sqlx::test]
async fn deleting_a_subject_removes_it_from_the_graph(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;

    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let response = client
        .send(Method::DELETE, &subject_path, json!(null))
        .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(
        client.get(&subject_path).await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test]
async fn opened_suggestions_are_categorized(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    client.open_suggestion(&subject_id).await;

    let overview = client.get("/api/knowledge-overview").await.body;
    let mathematics = overview["categories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|category| category["name"] == "Mathematics")
        .unwrap();
    let probability = find_subject(&overview, "Probability");
    assert_eq!(probability["category_ids"], json!([mathematics["id"]]));
}

#[sqlx::test]
async fn a_sentence_becomes_a_question_about_its_subject(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let request = json!({ "title": "I want to learn about entropy" });
    let response = client.send(Method::POST, "/api/subjects", request).await;

    let subject_path = format!(
        "/api/subjects/{}",
        response.body["subject_id"].as_str().unwrap()
    );
    let subject = client.get(&subject_path).await.body;
    assert_eq!(subject["title"], "Entropy");
    assert_eq!(
        subject["inquiries"][0]["question"],
        "I want to learn about entropy"
    );
}

#[sqlx::test]
async fn a_known_subject_with_a_long_title_keeps_its_lessons(database: PgPool) {
    let long_title = "Second law of thermodynamics";
    let mut lesson = entropy_lesson();
    lesson["related_subjects"][0]["title"] = json!(long_title);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    client.open_suggestion(&subject_id).await;

    let overview = client.get("/api/knowledge-overview").await.body;
    let known_subject = find_subject(&overview, long_title)["id"].clone();
    let request = json!({ "title": long_title });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    assert_eq!(response.body["subject_id"], known_subject);
}

#[sqlx::test]
async fn interactive_tools_are_kept_with_their_answer(database: PgPool) {
    let mut lesson = entropy_lesson();
    let plot = json!({
        "name": "function_plot",
        "inputs": ["a * log(x)"],
        "task": "Change a and see how the curve stretches.",
    });
    let single_matrix = json!({
        "name": "matrix_multiplication",
        "inputs": ["1, 2; 3, 4"],
        "task": "Multiply",
    });
    lesson["tools"] = json!([single_matrix, plot]);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    let subject = client
        .get(&format!("/api/subjects/{subject_id}"))
        .await
        .body;
    let saved_plot = json!({
        "kind": "function_plot",
        "expressions": ["a * log(x)"],
        "task": "Change a and see how the curve stretches.",
    });
    assert_eq!(subject["inquiries"][0]["tools"], json!([saved_plot]));
    assert_eq!(
        subject["useful_tools"],
        json!(["formula", "function_plot", "matrix_multiplication"])
    );
}
