use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn user_can_register_log_out_and_log_in(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let account = client.get("/api/account").await;
    assert_eq!(account.body["email"], "learner@example.com");

    client
        .send(Method::DELETE, "/api/session", json!(null))
        .await;
    assert_eq!(
        client.get("/api/account").await.status,
        StatusCode::UNAUTHORIZED
    );

    let credentials = json!({ "email": "Learner@Example.com", "password": "a long password" });
    let response = client.send(Method::POST, "/api/session", credentials).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(client.get("/api/account").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn logged_out_session_token_stops_working(database: PgPool) {
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .send(Method::DELETE, "/api/session", json!(null))
        .await;
    let session_count = sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM sessions"#)
        .fetch_one(&database)
        .await
        .unwrap();
    assert_eq!(session_count, 0);
}

#[sqlx::test]
async fn wrong_password_and_unknown_email_give_the_same_answer(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    for email in ["learner@example.com", "unknown@example.com"] {
        let credentials = json!({ "email": email, "password": "the wrong password" });
        let response = client.send(Method::POST, "/api/session", credentials).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            response.body["message"],
            "The email or password is incorrect"
        );
    }
}

#[sqlx::test]
async fn email_can_only_be_registered_once(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let credentials = json!({ "email": "LEARNER@example.com", "password": "a long password" });
    let response = client.send(Method::POST, "/api/account", credentials).await;
    assert_eq!(response.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn short_password_is_rejected(database: PgPool) {
    let mut client = TestClient::new(database, "unrestricted");
    let credentials = json!({ "email": "learner@example.com", "password": "short" });
    client.open_registration().await;
    let response = client.send(Method::POST, "/api/account", credentials).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn a_chosen_language_is_kept_and_used_for_lessons(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    client.introduce_entropy().await;
    assert_eq!(
        client.get("/api/account").await.body["language"],
        json!(null)
    );

    let path = "/api/account/language";
    let response = client
        .send(Method::PUT, path, json!({ "language": "nl" }))
        .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let response = client
        .send(Method::PUT, path, json!({ "language": "xx" }))
        .await;
    assert!(response.status.is_client_error());
    assert_eq!(client.get("/api/account").await.body["language"], "nl");

    let question = json!({ "title": "How do vaccines train the immune system?" });
    client.send(Method::POST, "/api/subjects", question).await;
    let requests = language_model.received_requests();
    let is_dutch = |request: &Value| request.to_string().contains("The learner chose Dutch");
    assert!(!is_dutch(&requests[0]));
    assert!(requests.len() > 1 && requests[1..].iter().all(is_dutch));
}

#[sqlx::test]
async fn a_chosen_appearance_is_kept(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let account = client.get("/api/account").await;
    assert_eq!(account.body["appearance"], Value::Null);

    let color = "#112233";
    let colors = json!({
        "background": color, "surface": color, "content": color, "muted": color, "border": color,
        "accent": color, "on-accent": color, "error": color, "highlight": color,
    });
    for color_choice in [
        json!({ "source": "system" }),
        json!({ "source": "preset", "presetName": "Violet Night" }),
        json!({ "source": "custom", "colors": colors }),
    ] {
        let appearance = json!({
            "colorChoice": color_choice,
            "roundingInRem": 1.25,
            "spacingInRem": 0.25,
            "fontFamily": "Serif",
        });
        let response = client
            .send(Method::PUT, "/api/account/appearance", appearance.clone())
            .await;
        assert_eq!(response.status, StatusCode::NO_CONTENT);
        let account = client.get("/api/account").await;
        assert_eq!(account.body["appearance"], appearance);
    }
    let invalid_appearance = json!({
        "colorChoice": { "source": "preset", "presetName": "\u{0}" },
        "roundingInRem": 1.25,
        "spacingInRem": 0.25,
        "fontFamily": "Serif",
    });
    let response = client
        .send(Method::PUT, "/api/account/appearance", invalid_appearance)
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn chosen_cloud_settings_are_kept(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let account = client.get("/api/account").await;
    assert_eq!(account.body["cloud_settings"], Value::Null);

    let mut settings = json!({
        "space": 0, "pushBetweenGroups": 100, "pushBetweenUnrelated": 50,
        "pullBetweenRelated": 50, "holdGroupsTogether": 50, "movement": 20,
    });
    let path = "/api/account/cloud-settings";
    let response = client.send(Method::PUT, path, settings.clone()).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let account = client.get("/api/account").await;
    assert_eq!(account.body["cloud_settings"], settings);

    settings["space"] = json!(101);
    let response = client.send(Method::PUT, path, settings).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}
