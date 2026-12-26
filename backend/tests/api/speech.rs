use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::State,
    http::{Method, StatusCode},
    routing::post,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::support::test_client::TestClient;

type ReceivedRequests = Arc<Mutex<Vec<Value>>>;

async fn start_voice_engine() -> (String, ReceivedRequests) {
    let received_requests = ReceivedRequests::default();
    let router = Router::new()
        .route("/v1/audio/speech", post(record_request))
        .with_state(received_requests.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (format!("http://{address}/v1"), received_requests)
}

async fn record_request(
    State(received_requests): State<ReceivedRequests>,
    Json(request): Json<Value>,
) -> &'static str {
    received_requests.lock().unwrap().push(request);
    "audio"
}

#[sqlx::test]
async fn text_is_read_aloud_in_the_languages_of_the_voice_engine(database: PgPool) {
    let (speech_url, received_requests) = start_voice_engine().await;
    let mut client = TestClient::hearing_speech(database.clone(), &speech_url).await;

    let languages = client.get("/api/spoken-languages").await.body;
    assert_eq!(languages["status"], "some");
    let japanese = "/api/speech?language_code=ja-JP&text=%E6%B0%B4";
    assert_eq!(client.get(japanese).await.status, StatusCode::OK);
    let request = received_requests.lock().unwrap().remove(0);
    assert_eq!(request["voice"], "jf_alpha");
    assert_eq!(request["input"], "水");

    let dutch = client.get("/api/speech?language_code=nl&text=hoi").await;
    assert_eq!(dutch.status, StatusCode::NOT_FOUND);
    let empty = client.get("/api/speech?language_code=ja&text=").await;
    assert_eq!(empty.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(received_requests.lock().unwrap().is_empty());

    client
        .send(Method::DELETE, "/api/session", json!(null))
        .await;
    let response = client.get(japanese).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn speech_is_optional(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let languages = client.get("/api/spoken-languages").await.body;
    assert_eq!(languages, json!({ "status": "none" }));
    let response = client.get("/api/speech?language_code=ja&text=a").await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}
