use axum::http::{Method, StatusCode};
use neural_tutor::{
    accounts::{
        credentials::{EmailAddress, Password},
        password::hash_password,
    },
    administration::administrator::insert_administrator,
};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::test_client::TestClient;

fn credentials(email: &str) -> Value {
    json!({ "email": email, "password": "a long password" })
}

pub async fn log_in_administrator(database: &PgPool) -> TestClient {
    let email = EmailAddress::parse("admin@example.com").unwrap();
    let password = Password::parse("a long password".to_owned()).unwrap();
    let password_hash = hash_password(password).await.unwrap();
    insert_administrator(database, &email, &password_hash)
        .await
        .unwrap();
    let mut administrator = TestClient::for_administration(database.clone());
    let response = administrator
        .send(
            Method::POST,
            "/api/session",
            credentials("admin@example.com"),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    administrator
}

#[sqlx::test]
async fn registration_is_closed_until_an_administrator_opens_it(database: PgPool) {
    let mut administrator = log_in_administrator(&database).await;
    let mut visitor = TestClient::new(database.clone(), "unrestricted");
    let policy = visitor.get("/api/registration").await.body;
    assert_eq!(policy, json!({ "policy": "closed" }));
    let user = credentials("user@example.com");
    let response = visitor
        .send(Method::POST, "/api/account", user.clone())
        .await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);

    let response = administrator
        .send(Method::POST, "/api/users", user.clone())
        .await;
    assert_eq!(response.status, StatusCode::CREATED);
    let response = visitor.send(Method::POST, "/api/session", user).await;
    assert_eq!(response.status, StatusCode::PRECONDITION_REQUIRED);

    let policy = json!({ "policy": "open" });
    administrator
        .send(Method::PUT, "/api/registration", policy)
        .await;
    let newcomer = credentials("newcomer@example.com");
    let response = visitor.send(Method::POST, "/api/account", newcomer).await;
    assert_eq!(response.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn administrators_can_reset_passwords_and_delete_users(database: PgPool) {
    let mut administrator = log_in_administrator(&database).await;
    let mut user = TestClient::registered(database, "user@example.com").await;
    let users = administrator.get("/api/users").await.body;
    assert_eq!(users[0]["email"], "user@example.com");
    let user_path = format!("/api/users/{}", users[0]["id"].as_str().unwrap());

    let access_token = json!({ "name": "assistant" });
    user.send(Method::POST, "/api/access-tokens", access_token)
        .await;

    let password = json!({ "password": "another long password" });
    administrator
        .send(Method::PUT, &format!("{user_path}/password"), password)
        .await;
    assert_eq!(
        user.get("/api/account").await.status,
        StatusCode::UNAUTHORIZED
    );
    let new_credentials = json!({
        "email": "user@example.com",
        "password": "another long password",
        "new_password": "my own password",
    });
    let response = user
        .send(Method::POST, "/api/account/fresh-start", new_credentials)
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(user.get("/api/access-tokens").await.body, json!([]));

    administrator
        .send(Method::DELETE, &user_path, json!(null))
        .await;
    assert_eq!(administrator.get("/api/users").await.body, json!([]));
    assert_eq!(
        user.get("/api/account").await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn application_users_and_administrators_are_separate(database: PgPool) {
    let mut administrator = log_in_administrator(&database).await;
    TestClient::registered(database.clone(), "user@example.com").await;

    let mut user_on_administration = TestClient::for_administration(database.clone());
    let response = user_on_administration
        .send(
            Method::POST,
            "/api/session",
            credentials("user@example.com"),
        )
        .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    for path in ["/api/users", "/api/administrators", "/api/registration"] {
        let response = user_on_administration.get(path).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    let mut administrator_on_application = TestClient::new(database, "unrestricted");
    let response = administrator_on_application
        .send(
            Method::POST,
            "/api/session",
            credentials("admin@example.com"),
        )
        .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let response = administrator_on_application.get("/api/users").await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    let administrators = administrator.get("/api/administrators").await.body;
    let own_path = format!(
        "/api/administrators/{}",
        administrators[0]["id"].as_str().unwrap()
    );
    let response = administrator
        .send(Method::DELETE, &own_path, json!(null))
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}
