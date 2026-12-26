use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::test_client::TestClient;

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
    let response = client.send(Method::POST, "/api/account", credentials).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}
