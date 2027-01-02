use std::sync::{Arc, Mutex};

use axum::{Json, Router, extract::State, routing::post};
use serde_json::{Value, json};
use tokio::{net::TcpListener, sync::Barrier};

pub struct FakeLanguageModel {
    pub base_url: String,
    received_requests: Arc<Mutex<Vec<Value>>>,
}

#[derive(Clone)]
struct FakeLanguageModelState {
    answers: Vec<String>,
    overlap: Arc<Barrier>,
    received_requests: Arc<Mutex<Vec<Value>>>,
}

impl FakeLanguageModel {
    pub async fn answering_in_turn(answers: Vec<String>) -> Self {
        let received_requests = Arc::new(Mutex::new(Vec::new()));
        let router = Router::new()
            .route("/v1/chat/completions", post(complete_chat))
            .with_state(FakeLanguageModelState {
                answers,
                overlap: Arc::new(Barrier::new(2)),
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

    pub async fn answering(answer: String) -> Self {
        Self::answering_in_turn(vec![answer]).await
    }

    pub async fn teaching_entropy() -> Self {
        Self::answering(entropy_lesson().to_string()).await
    }

    pub fn received_requests(&self) -> Vec<Value> {
        self.received_requests.lock().unwrap().clone()
    }
}

pub const CONFIRMED_WORD: &str = "microscopic";
pub const OVERLAPPING_WISH: &str = "Answer together with the other request";

async fn complete_chat(
    State(state): State<FakeLanguageModelState>,
    Json(request): Json<Value>,
) -> Json<Value> {
    let request_text = request.to_string();
    if request_text.contains("A learner asks to learn something") {
        let interpretation = json!({
            "subject_title": "Entropy",
        });
        return answer_chat(&interpretation.to_string());
    }
    if request_text.contains("First version:") {
        let judgements: Vec<Value> = request_text
            .split("First version:")
            .skip(1)
            .map(judge_versions)
            .collect();
        return answer_chat(&json!({ "judgements": judgements }).to_string());
    }
    if request_text.contains("This checks the connection") {
        return answer_chat(&json!({ "is_ready": true }).to_string());
    }
    if request_text.contains(OVERLAPPING_WISH) {
        state.overlap.wait().await;
    }
    let mut received_requests = state.received_requests.lock().unwrap();
    let answer = state
        .answers
        .get(received_requests.len())
        .or(state.answers.last())
        .unwrap();
    received_requests.push(request);
    answer_chat(answer)
}

fn judge_versions(versions: &str) -> Value {
    let correct_version = match versions.split_once("Second version:") {
        Some((first, _)) if first.contains(CONFIRMED_WORD) => "first",
        Some((_, second)) if second.contains(CONFIRMED_WORD) => "second",
        _ => "unsure",
    };
    json!({ "reasoning": "", "correct_version": correct_version })
}

fn answer_chat(answer: &str) -> Json<Value> {
    Json(json!({ "choices": [{ "message": { "content": answer } }] }))
}

pub fn entropy_lesson() -> Value {
    json!({
        "subject_title": "Entropy",
        "explanation": "Entropy counts the possible arrangements.",
        "citations": [],
        "depth": "goes_deeper",
        "subject_summary": "Entropy measures how many arrangements look the same.",
        "classification": { "categories": ["Science > Physics > Thermodynamics"], "scope": "medium" },
        "related_subjects": [
            {
                "title": "Probability",
                "summary": "How likely things are.",
                "classification": { "categories": ["Mathematics"], "scope": "medium" },
                "connection_kind": "explained_by",
                "taught_at_places": [],
            },
            {
                "title": "ENTROPY",
                "summary": "The subject itself.",
                "classification": { "categories": ["Science"], "scope": "medium" },
                "connection_kind": "related_to",
                "taught_at_places": [],
            },
        ],
        "practice_cards": [],
        "exercises": [],
        "tools": [],
        "tools_useful_for_subject": ["formula"],
        "new_custom_tools": [],
        "video_would_help": false,
    })
}
