use axum::http::{Method, StatusCode};
use neural_tutor::lesson_review::reviewer::{ReviewProgress, review_next_lesson};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    administration::log_in_administrator,
    support::{fake_language_model::FakeLanguageModel, test_client::TestClient},
};

const SHARED_MODEL_PATH: &str = "/api/shared-language-model";

struct SharedServer {
    administrator: TestClient,
    learner: TestClient,
    access_path: String,
}

fn shared_model(base_url: &str, limit: i32, api_key: Value) -> Value {
    json!({
        "name": "Patient teacher",
        "connection": {
            "provider": "open_ai_compatible",
            "base_url": base_url,
            "api_key": api_key,
            "model_name": "shared model",
        },
        "monthly_request_limit": limit,
    })
}

async fn send(client: &mut TestClient, method: Method, path: &str, body: Value) -> StatusCode {
    client.send(method, path, body).await.status
}

async fn use_shared_model(learner: &mut TestClient) -> StatusCode {
    let choice = json!({ "provider": "shared" });
    send(learner, Method::POST, "/api/language-models", choice).await
}

async fn share_model(database: &PgPool, base_url: &str, limit: i32) -> SharedServer {
    let mut administrator = log_in_administrator(database).await;
    let api_key = json!({ "action": "replace", "api_key": "shared key" });
    let model = shared_model(base_url, limit, api_key);
    let status = send(&mut administrator, Method::PUT, SHARED_MODEL_PATH, model).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut learner = TestClient::registered(database.clone(), "learner@example.com").await;
    assert_eq!(use_shared_model(&mut learner).await, StatusCode::CONFLICT);
    let users = administrator.get("/api/users").await.body;
    assert_eq!(users[0]["may_use_shared_model"], false);
    let access_path = format!(
        "/api/users/{}/shared-language-model",
        users[0]["id"].as_str().unwrap()
    );
    let status = send(&mut administrator, Method::PUT, &access_path, json!(null)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(use_shared_model(&mut learner).await, StatusCode::CREATED);
    SharedServer {
        administrator,
        learner,
        access_path,
    }
}

async fn learn(learner: &mut TestClient, title: &str) -> StatusCode {
    let subject = json!({ "title": title });
    send(learner, Method::POST, "/api/subjects", subject).await
}

async fn count_used_requests(server: &mut SharedServer) -> Value {
    let users = server.administrator.get("/api/users").await.body;
    let models = server.learner.get("/api/language-models").await.body;
    let used_count = models["shared_model"]["used_request_count"].clone();
    assert_eq!(users[0]["shared_request_count"], used_count);
    used_count
}

#[sqlx::test]
async fn the_shared_key_is_never_shown(database: PgPool) {
    let language_model = FakeLanguageModel::answering("not json".to_owned()).await;
    let mut server = share_model(&database, &language_model.base_url, 100).await;
    let expected_model = json!({
        "name": "Patient teacher",
        "connection": {
            "provider": "open_ai_compatible",
            "base_url": language_model.base_url,
            "model_name": "shared model",
            "api_key_status": "saved",
        },
        "monthly_request_limit": 100,
    });
    let shown_model = server.administrator.get(SHARED_MODEL_PATH).await.body;
    assert_eq!(shown_model, expected_model);

    let models = server.learner.get("/api/language-models").await.body;
    assert_eq!(models["connections"][0]["provider"], "shared");
    assert_eq!(
        models["shared_model"],
        json!({
            "name": "Patient teacher",
            "model_name": "shared model",
            "monthly_request_limit": 100,
            "used_request_count": 0,
        })
    );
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
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut server = share_model(&database, &language_model.base_url, 1).await;
    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);
    assert_eq!(count_used_requests(&mut server).await, 1);
    assert_eq!(
        learn(&mut server.learner, "Energy").await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(count_used_requests(&mut server).await, 1);

    let keep_key = json!({ "action": "keep" });
    let model = shared_model(&language_model.base_url, 2, keep_key);
    let administrator = &mut server.administrator;
    send(administrator, Method::PUT, SHARED_MODEL_PATH, model).await;
    assert_eq!(learn(&mut server.learner, "Energy").await, StatusCode::OK);

    sqlx::query("UPDATE shared_model_usage SET month = month - interval '1 month'")
        .execute(&database)
        .await
        .unwrap();
    assert_eq!(count_used_requests(&mut server).await, 0);

    server
        .learner
        .connect_language_model(&language_model.base_url)
        .await;
    assert_eq!(learn(&mut server.learner, "Matter").await, StatusCode::OK);
    assert_eq!(count_used_requests(&mut server).await, 0);
}

#[sqlx::test]
async fn access_can_be_withdrawn(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut server = share_model(&database, &language_model.base_url, 100).await;
    let administrator = &mut server.administrator;
    let access_path = &server.access_path;
    send(administrator, Method::DELETE, access_path, json!(null)).await;
    assert_eq!(
        learn(&mut server.learner, "Entropy").await,
        StatusCode::CONFLICT
    );
    send(administrator, Method::PUT, access_path, json!(null)).await;
    assert_eq!(learn(&mut server.learner, "Entropy").await, StatusCode::OK);
    send(
        administrator,
        Method::DELETE,
        SHARED_MODEL_PATH,
        json!(null),
    )
    .await;
    assert_eq!(administrator.get(SHARED_MODEL_PATH).await.body, json!(null));
    assert_eq!(
        learn(&mut server.learner, "Energy").await,
        StatusCode::CONFLICT
    );
}

#[sqlx::test]
async fn background_work_leaves_half_of_the_limit(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut server = share_model(&database, &language_model.base_url, 2).await;
    learn(&mut server.learner, "Entropy").await;
    let models = server.learner.get("/api/language-models").await.body;
    let path = format!(
        "/api/language-models/{}/purposes/lesson_review",
        models["selected_id"].as_str().unwrap()
    );
    send(&mut server.learner, Method::PUT, &path, json!(null)).await;

    let progress = review_next_lesson(&server.learner.state).await.unwrap();
    assert_eq!(progress, ReviewProgress::NothingToReview);
    let review_count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson_reviews")
        .fetch_one(&database)
        .await
        .unwrap();
    assert_eq!(review_count, 0);

    let keep_key = json!({ "action": "keep" });
    let model = shared_model(&language_model.base_url, 4, keep_key);
    let administrator = &mut server.administrator;
    send(administrator, Method::PUT, SHARED_MODEL_PATH, model).await;
    let progress = review_next_lesson(&server.learner.state).await.unwrap();
    assert_eq!(progress, ReviewProgress::LessonReviewed);
}

#[sqlx::test]
async fn only_administrators_manage_a_suitable_shared_model(database: PgPool) {
    let mut administrator = log_in_administrator(&database).await;
    let claude_code = json!({
        "connection": { "provider": "claude_code", "model_name": "sonnet" },
        "monthly_request_limit": 100,
    });
    let api_key = json!({ "action": "replace", "api_key": "shared key" });
    let unlimited = shared_model("http://localhost:1/v1", 0, api_key);
    for model in [claude_code, unlimited] {
        let status = send(&mut administrator, Method::PUT, SHARED_MODEL_PATH, model).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let api_key = json!({ "action": "replace", "api_key": "shared key" });
    let unreachable = shared_model("http://localhost:1/v1", 100, api_key);
    let status = send(
        &mut administrator,
        Method::PUT,
        SHARED_MODEL_PATH,
        unreachable,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    let model = administrator.get(SHARED_MODEL_PATH).await.body;
    assert_eq!(model, json!(null));

    let mut visitor = TestClient::for_administration(database);
    let status = visitor.get(SHARED_MODEL_PATH).await.status;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
