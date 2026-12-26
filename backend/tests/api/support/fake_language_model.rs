use std::sync::{Arc, Mutex};

use axum::{Json, Router, extract::State, routing::post};
use serde_json::{Value, json};
use tokio::net::TcpListener;

pub struct FakeLanguageModel {
    pub base_url: String,
    received_requests: Arc<Mutex<Vec<Value>>>,
}

#[derive(Clone)]
struct FakeLanguageModelState {
    answer: String,
    received_requests: Arc<Mutex<Vec<Value>>>,
}

impl FakeLanguageModel {
    pub async fn answering(answer: String) -> Self {
        let received_requests = Arc::new(Mutex::new(Vec::new()));
        let router = Router::new()
            .route("/v1/chat/completions", post(complete_chat))
            .with_state(FakeLanguageModelState {
                answer,
                received_requests: received_requests.clone(),
            });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self {
            base_url: format!("http://{address}/v1"),
            received_requests,
        }
    }

    pub async fn teaching_entropy() -> Self {
        let lesson = json!({
            "explanation": "Entropy counts the possible arrangements.",
            "depth": "goes_deeper",
            "subject_summary": "Entropy measures how many arrangements look the same.",
            "category_path": ["Science", "Physics", "Thermodynamics"],
            "related_subjects": [
                {
                    "title": "Probability",
                    "summary": "How likely things are.",
                    "connection_kind": "explained_by",
                },
                {
                    "title": "ENTROPY",
                    "summary": "The subject itself.",
                    "connection_kind": "related_to",
                },
            ],
        });
        Self::answering(lesson.to_string()).await
    }

    pub fn received_requests(&self) -> Vec<Value> {
        self.received_requests.lock().unwrap().clone()
    }
}

async fn complete_chat(
    State(state): State<FakeLanguageModelState>,
    Json(request): Json<Value>,
) -> Json<Value> {
    state.received_requests.lock().unwrap().push(request);
    Json(json!({ "choices": [{ "message": { "content": state.answer } }] }))
}
