use axum::http::{Method, StatusCode};
use neural_tutor::lesson_review::reviewer::{ReviewProgress, review_next_lesson};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    administration::log_in_administrator,
    support::{fake_language_model::FakeLanguageModel, test_client::TestClient},
};

const SHARED_MODELS_PATH: &str = "/api/shared-language-models";

struct SharedServer {
    language_model: FakeLanguageModel,
    administrator: TestClient,
    learner: TestClient,
    user_id: String,
}

struct OfferedModel {
    path: String,
    access_path: String,
    choice: Value,
}

fn shared_model(base_url: &str, limit: i32, tasks: &[&str]) -> Value {
    json!({
        "name": "Patient teacher",
        "connection": {
            "provider": "open_ai_compatible",
            "base_url": base_url,
            "api_key": { "action": "replace", "api_key": "shared key" },
            "model_name": "shared model",
        },
        "tasks": tasks,
        "monthly_request_limit": limit,
    })
}

async fn send(client: &mut TestClient, method: Method, path: &str, body: Value) -> StatusCode {
    client.send(method, path, body).await.status
}

async fn learn(learner: &mut TestClient, title: &str) -> StatusCode {
    let subject = json!({ "title": title });
    send(learner, Method::POST, "/api/subjects", subject).await
}

impl SharedServer {
    async fn start(database: &PgPool, language_model: FakeLanguageModel) -> Self {
        let mut administrator = log_in_administrator(database).await;
        let learner = TestClient::registered(database.clone(), "learner@example.com").await;
        let users = administrator.get("/api/users").await.body;
        Self {
            language_model,
            administrator,
            learner,
            user_id: users[0]["id"].as_str().unwrap().to_owned(),
        }
    }

    async fn teaching_entropy(database: &PgPool) -> Self {
        Self::start(database, FakeLanguageModel::teaching_entropy().await).await
    }

    async fn share(&mut self, limit: i32, tasks: &[&str]) -> OfferedModel {
        let model = shared_model(&self.language_model.base_url, limit, tasks);
        let administrator = &mut self.administrator;
        let status = send(administrator, Method::POST, SHARED_MODELS_PATH, model).await;
        assert_eq!(status, StatusCode::CREATED);
        let models = administrator.get(SHARED_MODELS_PATH).await.body;
        let id = models.as_array().unwrap().last().unwrap()["id"].clone();
        let id = id.as_str().unwrap();
        OfferedModel {
            path: format!("{SHARED_MODELS_PATH}/{id}"),
            access_path: format!("/api/users/{}/shared-language-models/{id}", self.user_id),
            choice: json!({ "provider": "shared", "shared_model_id": id }),
        }
    }

    async fn allow(&mut self, model: &OfferedModel, limit: Option<i32>) {
        let access = json!({ "monthly_request_limit": limit });
        let administrator = &mut self.administrator;
        let status = send(administrator, Method::PUT, &model.access_path, access).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    async fn choose(&mut self, model: &OfferedModel) -> StatusCode {
        let choice = model.choice.clone();
        send(
            &mut self.learner,
            Method::POST,
            "/api/language-models",
            choice,
        )
        .await
    }

    async fn show_models(&mut self) -> Value {
        self.learner.get("/api/language-models").await.body
    }

    async fn use_for(&mut self, position: usize, purpose: &str) -> StatusCode {
        let models = self.show_models().await;
        let id = models["connections"][position]["id"].as_str().unwrap();
        let path = format!("/api/language-models/{id}/{purpose}");
        send(&mut self.learner, Method::PUT, &path, json!(null)).await
    }

    async fn count_used_requests(&mut self) -> Value {
        let users = self.administrator.get("/api/users").await.body;
        let used_count = self.show_models().await["shared_models"][0]["used_request_count"].clone();
        assert_eq!(
            users[0]["shared_models"][0]["used_request_count"],
            used_count
        );
        used_count
    }
}

#[sqlx::test]
async fn the_shared_key_is_never_shown(database: PgPool) {
    let language_model = FakeLanguageModel::answering("not json".to_owned()).await;
    let mut server = SharedServer::start(&database, language_model).await;
    let model = server.share(100, &["lessons"]).await;
    let mut shown_models = server.administrator.get(SHARED_MODELS_PATH).await.body;
    let id = shown_models[0]["id"].take();
    let expected_model = json!({
        "id": null,
        "name": "Patient teacher",
        "connection": {
            "provider": "open_ai_compatible",
            "base_url": server.language_model.base_url,
            "model_name": "shared model",
            "api_key_status": "saved",
        },
        "tasks": ["lessons"],
        "monthly_request_limit": 100,
        "is_default": false,
    });
    assert_eq!(shown_models, json!([expected_model]));

    assert_eq!(server.choose(&model).await, StatusCode::CONFLICT);
    assert_eq!(server.show_models().await["shared_models"], json!([]));
    server.allow(&model, None).await;
    assert_eq!(server.choose(&model).await, StatusCode::CREATED);
    let models = server.show_models().await;
    assert_eq!(models["connections"][0]["shared_model_id"], id);
    let expected_model = json!({
        "id": id,
        "name": "Patient teacher",
        "model_name": "shared model",
        "tasks": ["lessons"],
        "monthly_request_limit": 100,
        "used_request_count": 0,
        "is_default": false,
    });
    assert_eq!(models["shared_models"], json!([expected_model]));

    let response = server
        .learner
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
    let message = "The language model of this server could not answer. Try again later";
    assert_eq!(response.body, json!({ "message": message }));
}

#[sqlx::test]
async fn requests_stop_at_the_monthly_limit(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let model = server.share(1, &["lessons"]).await;
    server.allow(&model, None).await;
    server.choose(&model).await;
    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);
    assert_eq!(server.count_used_requests().await, 1);
    let refused = learn(&mut server.learner, "Energy").await;
    assert_eq!(refused, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(server.count_used_requests().await, 1);

    server.allow(&model, Some(2)).await;
    assert_eq!(learn(&mut server.learner, "Energy").await, StatusCode::OK);
    let refused = learn(&mut server.learner, "Matter").await;
    assert_eq!(refused, StatusCode::TOO_MANY_REQUESTS);

    sqlx::query("UPDATE shared_model_usage SET month = month - interval '1 month'")
        .execute(&database)
        .await
        .unwrap();
    assert_eq!(server.count_used_requests().await, 0);

    let base_url = server.language_model.base_url.clone();
    server.learner.connect_language_model(&base_url).await;
    assert_eq!(learn(&mut server.learner, "Matter").await, StatusCode::OK);
    assert_eq!(server.count_used_requests().await, 0);
}

#[sqlx::test]
async fn each_model_has_its_own_tasks_and_limit(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let teacher = server.share(1, &["lessons"]).await;
    let builder = server.share(5, &["tool_building"]).await;
    for model in [&teacher, &builder] {
        server.allow(model, None).await;
        assert_eq!(server.choose(model).await, StatusCode::CREATED);
    }
    let models = server.show_models().await;
    assert_eq!(models["selected_id"], models["connections"][0]["id"]);

    assert_eq!(server.use_for(1, "selection").await, StatusCode::CONFLICT);
    let refused = server.use_for(0, "purposes/tool_building").await;
    assert_eq!(refused, StatusCode::CONFLICT);
    let accepted = server.use_for(1, "purposes/tool_building").await;
    assert_eq!(accepted, StatusCode::NO_CONTENT);

    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);
    let models = server.show_models().await["shared_models"].take();
    assert_eq!(models[0]["used_request_count"], 1);
    assert_eq!(models[1]["used_request_count"], 0);

    let mut changed = shared_model(&server.language_model.base_url, 9, &["web_search"]);
    changed["connection"]["api_key"] = json!({ "action": "keep" });
    let administrator = &mut server.administrator;
    let status = send(administrator, Method::PUT, &teacher.path, changed).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let refused = learn(&mut server.learner, "Energy").await;
    assert_eq!(refused, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn a_model_without_lessons_never_becomes_the_default(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let builder = server.share(5, &["tool_building"]).await;
    server.allow(&builder, None).await;
    server.choose(&builder).await;
    assert_eq!(server.show_models().await["selected_id"], json!(null));

    let base_url = server.language_model.base_url.clone();
    let first_id = server.learner.connect_language_model(&base_url).await;
    let second_id = server.learner.connect_language_model(&base_url).await;
    let path = format!("/api/language-models/{second_id}");
    send(&mut server.learner, Method::DELETE, &path, json!(null)).await;
    assert_eq!(server.show_models().await["selected_id"], first_id);
    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);
}

#[sqlx::test]
async fn learners_start_with_the_default_until_they_choose(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let thorough = server.share(5, &["lessons"]).await;
    let normal = server.share(5, &["lessons"]).await;
    let builder = server.share(5, &["tool_building"]).await;
    for (model, expected_status) in [
        (&thorough, StatusCode::NO_CONTENT),
        (&normal, StatusCode::NO_CONTENT),
        (&builder, StatusCode::CONFLICT),
    ] {
        let path = format!("{}/default", model.path);
        let administrator = &mut server.administrator;
        let status = send(administrator, Method::PUT, &path, json!(null)).await;
        assert_eq!(status, expected_status);
    }
    let models = server.administrator.get(SHARED_MODELS_PATH).await.body;
    let defaults = [0, 1, 2].map(|position| models[position]["is_default"].clone());
    assert_eq!(defaults, [false, true, false]);

    for model in [&thorough, &normal] {
        server.allow(model, None).await;
    }
    server.choose(&normal).await;
    server.choose(&thorough).await;
    let models = server.show_models().await;
    assert_eq!(models["shared_models"][0]["is_default"], true);
    assert_eq!(models["selected_id"], models["connections"][0]["id"]);
    server.use_for(1, "selection").await;
    let models = server.show_models().await;
    assert_eq!(models["selected_id"], models["connections"][1]["id"]);

    let mut changed = shared_model(&server.language_model.base_url, 5, &["web_search"]);
    changed["connection"]["api_key"] = json!({ "action": "keep" });
    let administrator = &mut server.administrator;
    send(administrator, Method::PUT, &normal.path, changed).await;
    let models = administrator.get(SHARED_MODELS_PATH).await.body;
    assert_eq!(models[1]["is_default"], false);

    let path = format!("{}/default", thorough.path);
    for (method, expected) in [(Method::PUT, true), (Method::DELETE, false)] {
        let administrator = &mut server.administrator;
        send(administrator, method, &path, json!(null)).await;
        let models = administrator.get(SHARED_MODELS_PATH).await.body;
        assert_eq!(models[0]["is_default"], expected);
    }
}

#[sqlx::test]
async fn access_can_be_withdrawn(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let model = server.share(100, &["lessons"]).await;
    server.allow(&model, None).await;
    server.choose(&model).await;
    let no_body = json!(null);
    let administrator = &mut server.administrator;
    send(
        administrator,
        Method::DELETE,
        &model.access_path,
        no_body.clone(),
    )
    .await;
    let refused = learn(&mut server.learner, "Entropy").await;
    assert_eq!(refused, StatusCode::CONFLICT);
    server.allow(&model, None).await;
    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);

    let administrator = &mut server.administrator;
    send(administrator, Method::DELETE, &model.path, no_body).await;
    let models = administrator.get(SHARED_MODELS_PATH).await.body;
    assert_eq!(models, json!([]));
    let refused = learn(&mut server.learner, "Energy").await;
    assert_eq!(refused, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn background_work_leaves_half_of_the_limit_for_lessons(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let model = server.share(2, &["lessons", "lesson_review"]).await;
    server.allow(&model, None).await;
    server.choose(&model).await;
    learn(&mut server.learner, "Entropy").await;
    server.use_for(0, "purposes/lesson_review").await;

    let progress = review_next_lesson(&server.learner.state).await.unwrap();
    assert_eq!(progress, ReviewProgress::NothingToReview);
    let review_count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson_reviews")
        .fetch_one(&database)
        .await
        .unwrap();
    assert_eq!(review_count, 0);

    server.allow(&model, Some(4)).await;
    let progress = review_next_lesson(&server.learner.state).await.unwrap();
    assert_eq!(progress, ReviewProgress::LessonReviewed);
}

#[sqlx::test]
async fn background_work_uses_the_whole_limit_of_its_own_model(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let base_url = server.language_model.base_url.clone();
    server.learner.connect_language_model(&base_url).await;
    learn(&mut server.learner, "Entropy").await;
    let model = server.share(1, &["lesson_review"]).await;
    server.allow(&model, None).await;
    server.choose(&model).await;
    server.use_for(1, "purposes/lesson_review").await;
    let progress = review_next_lesson(&server.learner.state).await.unwrap();
    assert_eq!(progress, ReviewProgress::LessonReviewed);
}

#[sqlx::test]
async fn only_administrators_manage_suitable_shared_models(database: PgPool) {
    let mut server = SharedServer::teaching_entropy(&database).await;
    let base_url = server.language_model.base_url.clone();
    let mut claude_code = shared_model(&base_url, 100, &["lessons"]);
    claude_code["connection"] = json!({ "provider": "claude_code", "model_name": "sonnet" });
    let unlimited = shared_model(&base_url, 0, &["lessons"]);
    let useless = shared_model(&base_url, 100, &[]);
    let unreachable = shared_model("http://localhost:1/v1", 100, &["lessons"]);
    for (model, expected_status) in [
        (claude_code, StatusCode::UNPROCESSABLE_ENTITY),
        (unlimited, StatusCode::UNPROCESSABLE_ENTITY),
        (useless, StatusCode::UNPROCESSABLE_ENTITY),
        (unreachable, StatusCode::BAD_GATEWAY),
    ] {
        let administrator = &mut server.administrator;
        let status = send(administrator, Method::POST, SHARED_MODELS_PATH, model).await;
        assert_eq!(status, expected_status);
    }
    let models = server.administrator.get(SHARED_MODELS_PATH).await.body;
    assert_eq!(models, json!([]));

    let mut visitor = TestClient::for_administration(database);
    let status = visitor.get(SHARED_MODELS_PATH).await.status;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
