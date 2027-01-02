use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, OVERLAPPING_WISH, entropy_lesson},
    test_client::{TestClient, TestResponse},
};

fn plan(chapter_titles: &[&str]) -> Value {
    let chapters: Vec<Value> = chapter_titles
        .iter()
        .map(|title| json!({ "title": title, "goal": format!("Explain {title}.") }))
        .collect();
    json!({
        "approach": "From everyday mixing to counting.",
        "chapters": chapters,
        "subject_summary": "Entropy is about arrangements.",
        "classification": { "categories": ["Science > Physics"], "scope": "medium" },
    })
}

struct Learner {
    client: TestClient,
    language_model: FakeLanguageModel,
    subject_path: String,
}

impl Learner {
    async fn with_plan(database: PgPool, later_answers: &[Value]) -> Self {
        let mut answers = vec![plan(&["Mixing", "Counting", "Engines"]).to_string()];
        answers.extend(later_answers.iter().map(Value::to_string));
        let language_model = FakeLanguageModel::answering_in_turn(answers).await;
        let mut client = TestClient::registered(database, "learner@example.com").await;
        client
            .connect_language_model(&language_model.base_url)
            .await;
        let mut learner = Self {
            client,
            language_model,
            subject_path: String::new(),
        };
        learner.request_plan("Understand why ice melts").await;
        learner
    }

    async fn request_plan(&mut self, wish: &str) {
        let request = json!({ "title": "Entropy", "wish": wish });
        let response = self
            .client
            .send(Method::POST, "/api/learning-plans", request)
            .await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        let subject_id = response.body["subject_id"].as_str().unwrap();
        self.subject_path = format!("/api/subjects/{subject_id}");
    }

    async fn load_subject(&mut self) -> Value {
        self.client.get(&self.subject_path).await.body
    }

    async fn load_chapters(&mut self) -> Vec<Value> {
        let subject = self.load_subject().await;
        subject["plan"]["chapters"].as_array().unwrap().clone()
    }

    async fn open_chapter(&mut self, chapter: &Value) -> TestResponse {
        let chapter_id = chapter["id"].as_str().unwrap();
        let path = format!("{}/chapters/{chapter_id}/lesson", self.subject_path);
        self.client.send(Method::POST, &path, json!(null)).await
    }

    async fn save_chapters(&mut self, chapters: Value) -> StatusCode {
        let path = format!("{}/learning-plan/chapters", self.subject_path);
        let request = json!({ "chapters": chapters });
        self.client.send(Method::PUT, &path, request).await.status
    }
}

fn list_titles(chapters: &[Value]) -> Vec<&str> {
    chapters
        .iter()
        .map(|chapter| chapter["title"].as_str().unwrap())
        .collect()
}

#[sqlx::test]
async fn chapters_are_taught_when_they_are_opened(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["video_would_help"] = json!(true);
    let mut learner = Learner::with_plan(database, &[lesson]).await;
    let subject = learner.load_subject().await;
    assert_eq!(subject["inquiries"], json!([]));
    assert_eq!(subject["plan"]["wish"], "Understand why ice melts");
    let chapters = learner.load_chapters().await;
    assert_eq!(list_titles(&chapters), ["Mixing", "Counting", "Engines"]);

    for video_would_help in [true, false] {
        let response = learner.open_chapter(&chapters[1]).await;
        assert_eq!(response.status, StatusCode::OK);
        let expected = json!({ "video_would_help": video_would_help });
        assert_eq!(response.body, expected);
    }
    let requests = learner.language_model.received_requests();
    assert_eq!(requests.len(), 2);
    let lesson_request = requests[1].to_string();
    for expected in [
        "Current chapter: Counting",
        "Understand why ice melts",
        "Mixing",
    ] {
        assert!(lesson_request.contains(expected));
    }

    let inquiry = learner.load_subject().await["inquiries"][0].clone();
    assert_eq!(inquiry["chapter_id"], chapters[1]["id"]);
    let question = json!({ "question": "Why?", "parent_inquiry_id": inquiry["id"] });
    let path = format!("{}/inquiries", learner.subject_path);
    learner.client.send(Method::POST, &path, question).await;
    let subject = learner.load_subject().await;
    assert_eq!(subject["inquiries"][1]["chapter_id"], chapters[1]["id"]);
    assert_eq!(subject["plan"]["chapters"][1]["has_lesson"], true);
}

#[sqlx::test]
async fn a_changed_wish_only_replaces_unopened_chapters(database: PgPool) {
    let new_plan = plan(&["mixing", "Black holes"]);
    let mut learner = Learner::with_plan(database, &[entropy_lesson(), new_plan]).await;
    let chapters = learner.load_chapters().await;
    learner.open_chapter(&chapters[0]).await;

    learner.request_plan("").await;
    assert_eq!(learner.load_chapters().await.len(), 3);

    let plan_path = format!("{}/learning-plan", learner.subject_path);
    let request = json!({ "wish": "Space instead of engines" });
    let client = &mut learner.client;
    let response = client.send(Method::PUT, &plan_path, request).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let changed_chapters = learner.load_chapters().await;
    assert_eq!(list_titles(&changed_chapters), ["Mixing", "Black holes"]);
    assert_eq!(changed_chapters[0]["id"], chapters[0]["id"]);
}

#[sqlx::test]
async fn learners_shape_their_own_plan(database: PgPool) {
    let mut learner = Learner::with_plan(database.clone(), &[entropy_lesson()]).await;
    let chapters = learner.load_chapters().await;
    learner.open_chapter(&chapters[0]).await;

    let mut engines = chapters[2].clone();
    engines["state"] = json!("understood");
    let own_chapter = json!({ "id": null, "title": "My idea", "goal": "", "state": "open" });
    let edited_chapters = json!([engines, own_chapter]);
    let status = learner.save_chapters(edited_chapters).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let edited_chapters = learner.load_chapters().await;
    assert_eq!(list_titles(&edited_chapters), ["Engines", "My idea"]);
    assert_eq!(edited_chapters[0]["state"], "understood");
    let subject = learner.load_subject().await;
    assert_eq!(subject["inquiries"][0]["chapter_id"], json!(null));

    let untitled = json!([{ "id": null, "title": " ", "goal": "", "state": "open" }]);
    let status = learner.save_chapters(untitled).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let removed_chapter = json!([chapters[1]]);
    assert_eq!(
        learner.save_chapters(removed_chapter).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(learner.load_chapters().await.len(), 2);

    let plan_path = format!("{}/learning-plan", learner.subject_path);
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::DELETE, &plan_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    let client = &mut learner.client;
    let response = client.send(Method::DELETE, &plan_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let subject = learner.load_subject().await;
    assert_eq!(subject["plan"], json!(null));
    assert_eq!(subject["inquiries"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn passing_the_test_of_a_chapter_marks_it_understood(database: PgPool) {
    let quiz = json!({
        "exercises": [
            {
                "kind": "short_answer",
                "question": "Which way does it go?",
                "other_texts": [],
                "explanation": "More arrangements.",
                "answers": ["up"],
                "unit": "",
            },
        ],
    });
    let mut learner = Learner::with_plan(database.clone(), &[entropy_lesson(), quiz]).await;
    let chapters = learner.load_chapters().await;
    let describe_quiz_path = |chapter: &Value| {
        let chapter_id = chapter["id"].as_str().unwrap();
        format!("{}/chapters/{chapter_id}/quizzes", learner.subject_path)
    };
    let (first_path, second_path) = (
        describe_quiz_path(&chapters[0]),
        describe_quiz_path(&chapters[1]),
    );
    learner.open_chapter(&chapters[0]).await;

    let client = &mut learner.client;
    let unopened = client.send(Method::POST, &second_path, json!(null)).await;
    assert_eq!(unopened.status, StatusCode::UNPROCESSABLE_ENTITY);
    let quiz = client.send(Method::POST, &first_path, json!(null)).await;
    let quiz_id = quiz.body["id"].as_str().unwrap();
    let answers = json!({ "answers": [{ "kind": "short_answer", "answer": "up" }] });
    let answers_path = format!("/api/quizzes/{quiz_id}/answers");
    let result = client.send(Method::POST, &answers_path, answers).await;
    assert_eq!(result.status, StatusCode::OK, "{}", result.body);
    assert_eq!(result.body["mastery"], json!(null));
    let chapter_overview = client.get(&first_path).await.body;
    assert_eq!(chapter_overview["completed"][0]["id"], quiz_id);
    let subject_quizzes_path =
        first_path.split("/chapters").next().unwrap().to_owned() + "/quizzes";
    let subject_overview = client.get(&subject_quizzes_path).await.body;
    assert_eq!(subject_overview["completed"], json!([]));

    let states: Vec<Value> = learner
        .load_chapters()
        .await
        .iter()
        .map(|chapter| chapter["state"].clone())
        .collect();
    assert_eq!(states, ["understood", "open", "open"]);

    let state_path = format!(
        "/api/chapters/{}/state",
        chapters[0]["id"].as_str().unwrap()
    );
    let request = json!({ "state": "open" });
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger
        .send(Method::PUT, &state_path, request.clone())
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    learner.client.send(Method::PUT, &state_path, request).await;
    assert_eq!(learner.load_chapters().await[0]["state"], "open");
}

#[sqlx::test]
async fn an_extended_plan_keeps_every_chapter(database: PgPool) {
    let addition = plan(&["counting", "Black holes"]);
    let mut learner = Learner::with_plan(database.clone(), &[addition]).await;
    let chapters = learner.load_chapters().await;
    let path = format!("{}/learning-plan/chapters", learner.subject_path);
    let request = json!({ "title": "Space", "wish": "Ice first, then space" });

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::POST, &path, request.clone()).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    let response = learner.client.send(Method::POST, &path, request).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT, "{}", response.body);
    let extended_chapters = learner.load_chapters().await;
    assert_eq!(
        list_titles(&extended_chapters),
        ["Mixing", "Counting", "Engines", "Black holes"]
    );
    assert_eq!(extended_chapters[..3], chapters[..]);
    let subject = learner.load_subject().await;
    assert_eq!(subject["title"], "Entropy");
    assert_eq!(subject["plan"]["wish"], "Ice first, then space");
    let plan_request = learner.language_model.received_requests()[1].to_string();
    assert!(plan_request.contains("The learner's request: Space"));
}

#[sqlx::test]
async fn a_full_plan_is_not_extended(database: PgPool) {
    let mut learner = Learner::with_plan(database, &[]).await;
    let chapter = json!({ "id": null, "title": "Idea", "goal": "", "state": "open" });
    learner.save_chapters(json!(vec![chapter; 50])).await;
    let path = format!("{}/learning-plan/chapters", learner.subject_path);
    let request = json!({ "title": "Space", "wish": "" });
    let response = learner.client.send(Method::POST, &path, request).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(learner.language_model.received_requests().len(), 1);
}

#[sqlx::test]
async fn a_new_plan_continues_from_an_earlier_one(database: PgPool) {
    let mut learner = Learner::with_plan(database.clone(), &[plan(&["Stars"])]).await;
    let path = format!("{}/learning-plan/continuations", learner.subject_path);
    let request = json!({ "title": "Space", "wish": "I already learned mixing" });
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::POST, &path, request.clone()).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    let client = &mut learner.client;
    let response = client.send(Method::POST, &path, request.clone()).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    let new_subject_id = response.body["subject_id"].as_str().unwrap();
    let new_subject = client
        .get(&format!("/api/subjects/{new_subject_id}"))
        .await
        .body;
    assert_eq!(new_subject["title"], "Space");
    assert_eq!(new_subject["plan"]["wish"], "I already learned mixing");
    let overview = client.get("/api/knowledge-overview").await.body;
    let earlier_subject_id = learner.subject_path.rsplit('/').next().unwrap();
    let connection = json!({
        "from_subject_id": new_subject_id,
        "to_subject_id": earlier_subject_id,
        "kind": "prerequisite",
    });
    assert_eq!(overview["connections"], json!([connection]));

    for title in ["Space", "Entropy"] {
        let request = json!({ "title": title, "wish": "" });
        let response = learner.client.send(Method::POST, &path, request).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(learner.load_chapters().await.len(), 3);
}

#[sqlx::test]
async fn next_directions_fit_the_plan(database: PgPool) {
    let directions = json!([{ "title": "Black holes", "reason": "You can use entropy." }]);
    let answer = json!({ "directions": directions });
    let mut learner = Learner::with_plan(database.clone(), &[entropy_lesson(), answer]).await;
    let chapters = learner.load_chapters().await;
    learner.open_chapter(&chapters[0]).await;
    let entropy_id = learner.subject_path.rsplit('/').next().unwrap();
    learner.client.open_suggestion(entropy_id).await;
    let path = format!("{}/learning-plan/next-directions", learner.subject_path);
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::POST, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    let response = learner.client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    assert_eq!(response.body, directions);
    let request = learner.language_model.received_requests()[2].to_string();
    for expected in ["Mixing", "Understand why ice melts", "Probability"] {
        assert!(request.contains(expected));
    }
}

#[sqlx::test]
async fn unopened_suggestions_may_become_next_directions(database: PgPool) {
    let no_directions = json!({ "directions": [] });
    let mut learner = Learner::with_plan(database, &[entropy_lesson(), no_directions]).await;
    let chapters = learner.load_chapters().await;
    learner.open_chapter(&chapters[0]).await;
    let subject = learner.load_subject().await;
    assert_eq!(subject["suggestions"][0]["title"], "Probability");

    let path = format!("{}/learning-plan/next-directions", learner.subject_path);
    let response = learner.client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
    let request = learner.language_model.received_requests()[2].to_string();
    assert!(!request.contains("Probability"));
}

#[sqlx::test]
async fn overlapping_requests_do_not_mix_their_plans(database: PgPool) {
    let answers = vec![plan(&["Mixing", "Counting"]).to_string()];
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut first = TestClient::registered(database, "learner@example.com").await;
    first.connect_language_model(&language_model.base_url).await;
    let mut second = first.clone();
    let request = json!({ "title": "Entropy", "wish": OVERLAPPING_WISH });
    let path = "/api/learning-plans";
    let (response, other_response) = tokio::join!(
        first.send(Method::POST, path, request.clone()),
        second.send(Method::POST, path, request),
    );
    assert_eq!(language_model.received_requests().len(), 2);
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(other_response.status, StatusCode::OK);
    assert_eq!(response.body, other_response.body);
    let subject_id = response.body["subject_id"].as_str().unwrap();
    let subject = first.get(&format!("/api/subjects/{subject_id}")).await.body;
    let chapters = subject["plan"]["chapters"].as_array().unwrap();
    assert_eq!(list_titles(chapters), ["Mixing", "Counting"]);
}

#[sqlx::test]
async fn continuing_with_a_suggestion_connects_the_subjects_once(database: PgPool) {
    let answers = [entropy_lesson(), plan(&["Dice"])];
    let mut learner = Learner::with_plan(database, &answers).await;
    let chapters = learner.load_chapters().await;
    learner.open_chapter(&chapters[0]).await;
    let path = format!("{}/learning-plan/continuations", learner.subject_path);
    let request = json!({ "title": "Probability", "wish": "" });
    let response = learner.client.send(Method::POST, &path, request).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    let overview = learner.client.get("/api/knowledge-overview").await.body;
    assert_eq!(overview["connections"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn overlapping_extensions_never_overfill_a_plan(database: PgPool) {
    let answers = [plan(&["Stars", "Planets"]), plan(&["Moons", "Comets"])];
    let mut learner = Learner::with_plan(database, &answers).await;
    let chapter = json!({ "id": null, "title": "Idea", "goal": "", "state": "open" });
    learner.save_chapters(json!(vec![chapter; 48])).await;
    let path = format!("{}/learning-plan/chapters", learner.subject_path);
    let request = json!({ "title": "Space", "wish": OVERLAPPING_WISH });
    let mut other_client = learner.client.clone();
    let (first, second) = tokio::join!(
        learner.client.send(Method::POST, &path, request.clone()),
        other_client.send(Method::POST, &path, request),
    );
    assert_eq!(learner.language_model.received_requests().len(), 3);
    let mut statuses = [first.status, second.status];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::NO_CONTENT, StatusCode::UNPROCESSABLE_ENTITY]
    );
    assert_eq!(learner.load_chapters().await.len(), 50);
}
