use axum::http::{Method, StatusCode};
use neural_tutor::{
    accounts::{
        credentials::{EmailAddress, Password},
        password::hash_password,
        user::{PasswordOrigin, UserInsertion, insert_user},
    },
    custom_tools::builder::BuildingProgress,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};

use crate::{
    administration::log_in_administrator,
    custom_tools::{Learner, build, built_tool, learn_with_builder, lesson_with_new_tool},
    support::test_client::{TestClient, TestResponse},
};

const EMAIL: &str = "learner@example.com";
const FIRST_PASSWORD: &str = "a long password";
const TEMPORARY_PASSWORD: &str = "a temporary password";
const NEW_PASSWORD: &str = "my own new password";

async fn log_in(client: &mut TestClient, password: &str) -> TestResponse {
    let credentials = json!({ "email": EMAIL, "password": password });
    client.send(Method::POST, "/api/session", credentials).await
}

async fn renew_recovery_code(client: &mut TestClient, password: &str) -> TestResponse {
    let confirmation = json!({ "password": password });
    client
        .send(Method::POST, "/api/account/recovery-code", confirmation)
        .await
}

async fn recover(client: &mut TestClient, code: &str) -> TestResponse {
    let recovery = json!({
        "email": EMAIL,
        "recovery_code": code,
        "new_password": NEW_PASSWORD,
    });
    client
        .send(Method::POST, "/api/account/recovery", recovery)
        .await
}

async fn replace_password(client: &mut TestClient, path: &str, password: &str) -> TestResponse {
    let request = json!({ "email": EMAIL, "password": password, "new_password": NEW_PASSWORD });
    client.send(Method::POST, path, request).await
}

async fn reset_password(database: &PgPool) {
    let mut administrator = log_in_administrator(database).await;
    let users = administrator.get("/api/users").await.body;
    let path = format!("/api/users/{}/password", users[0]["id"].as_str().unwrap());
    let password = json!({ "password": TEMPORARY_PASSWORD });
    let response = administrator.send(Method::PUT, &path, password).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
}

async fn learn(database: &PgPool) -> (Learner, String) {
    let answers = vec![lesson_with_new_tool(), built_tool("secret_code()")];
    let mut learner = learn_with_builder(database, answers).await;
    let response = renew_recovery_code(&mut learner.client, FIRST_PASSWORD).await;
    let code = response.body["recovery_code"].as_str().unwrap().to_owned();
    (learner, code)
}

async fn show_titles(client: &mut TestClient) -> Vec<Value> {
    let overview = client.get("/api/knowledge-overview").await;
    let subjects = overview.body["subjects"].as_array().unwrap().clone();
    let titles = subjects.iter().map(|subject| subject["title"].clone());
    titles.collect()
}

async fn list_connections(client: &mut TestClient) -> Vec<Value> {
    let response = client.get("/api/language-models").await;
    assert_eq!(response.status, StatusCode::OK);
    response.body["connections"].as_array().unwrap().clone()
}

async fn read_whole_database(database: &PgPool) -> String {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(database)
    .await
    .unwrap();
    assert!(tables.len() > 30);
    let mut content = String::new();
    for table in tables {
        let query = AssertSqlSafe(format!("SELECT row_to_json({table})::text FROM {table}"));
        let rows: Vec<String> = sqlx::query_scalar(query).fetch_all(database).await.unwrap();
        content.extend(rows);
    }
    content.to_lowercase()
}

fn contains(database_content: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    let readable = database_content.contains(&text);
    let capitalized = text[..1].to_uppercase() + &text[1..];
    let encoded = [text, capitalized].map(hex::encode);
    readable || encoded.iter().any(|text| database_content.contains(text))
}

#[sqlx::test]
async fn the_database_holds_nothing_readable(database: PgPool) {
    let (mut learner, code) = learn(&database).await;
    build(&learner.client).await;
    let subjects = learner.client.get("/api/knowledge-overview").await.body;
    let subject_id = subjects["subjects"][0]["id"].as_str().unwrap().to_owned();
    let note = json!({ "content": "my private thoughts", "anchor": null });
    let path = format!("/api/subjects/{subject_id}/notes");
    learner.client.send(Method::POST, &path, note).await;

    let content = read_whole_database(&database).await;
    assert!(contains(&content, EMAIL));
    for secret in [
        "entropy",
        "arrangements",
        "probability",
        "thermodynamics",
        "particle",
        "secret_code",
        "31415",
        "private thoughts",
        "secret key",
        "test model",
        &code,
    ] {
        assert!(!contains(&content, secret), "{secret} can be read");
    }
}

#[sqlx::test]
async fn a_reset_password_opens_nothing_without_the_recovery_code(database: PgPool) {
    let (mut learner, code) = learn(&database).await;
    reset_password(&database).await;
    let client = &mut learner.client;
    assert_eq!(
        client.get("/api/account").await.status,
        StatusCode::UNAUTHORIZED
    );
    let response = log_in(client, TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::LOCKED);
    let response =
        replace_password(client, "/api/account/first-password", TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let wrong_code = "0".repeat(32);
    for code in ["", "short", &wrong_code] {
        let response = recover(client, code).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let response = recover(client, &code.to_lowercase()).await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(!list_connections(client).await.is_empty());
    assert!(show_titles(client).await.contains(&json!("Entropy")));
    let response = log_in(client, TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(log_in(client, NEW_PASSWORD).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn a_learner_without_the_code_can_start_over(database: PgPool) {
    let (mut learner, code) = learn(&database).await;
    let client = &mut learner.client;
    let path = "/api/account/fresh-start";
    let response = replace_password(client, path, FIRST_PASSWORD).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert!(!show_titles(client).await.is_empty());

    reset_password(&database).await;
    let response = replace_password(client, path, "a wrong password").await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let response = replace_password(client, path, TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.body["new_recovery_code"].is_string());
    assert!(show_titles(client).await.is_empty());
    assert!(list_connections(client).await.is_empty());
    let response = recover(client, &code).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn a_changed_password_and_code_replace_the_old_ones(database: PgPool) {
    let (mut learner, old_code) = learn(&database).await;
    let client = &mut learner.client;
    let response = renew_recovery_code(client, "a wrong password").await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let response = renew_recovery_code(client, FIRST_PASSWORD).await;
    let new_code = response.body["recovery_code"].as_str().unwrap().to_owned();
    let change = json!({ "password": FIRST_PASSWORD, "new_password": NEW_PASSWORD });
    let path = "/api/account/password";
    let access_token = json!({ "name": "assistant" });
    client
        .send(Method::POST, "/api/access-tokens", access_token)
        .await;
    let response = client.send(Method::PUT, path, change.clone()).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(client.get("/api/access-tokens").await.body, json!([]));
    let response = client.send(Method::PUT, path, change).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(show_titles(client).await.contains(&json!("Entropy")));

    let response = log_in(client, FIRST_PASSWORD).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let response = recover(client, &old_code).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(recover(client, &new_code).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn background_work_waits_until_the_learner_is_logged_in(database: PgPool) {
    let (mut learner, _) = learn(&database).await;
    let client = &mut learner.client;
    client
        .send(Method::DELETE, "/api/session", json!(null))
        .await;
    assert_eq!(build(client).await, BuildingProgress::NothingToBuild);
    log_in(client, FIRST_PASSWORD).await;
    client.get("/api/account").await;
    assert_eq!(build(client).await, BuildingProgress::ToolAttempted);
}

#[sqlx::test]
async fn an_account_made_by_an_administrator_needs_its_own_password(database: PgPool) {
    let mut administrator = log_in_administrator(&database).await;
    let account = json!({ "email": EMAIL, "password": TEMPORARY_PASSWORD });
    administrator
        .send(Method::POST, "/api/users", account)
        .await;
    let mut client = TestClient::new(database, "unrestricted");
    let response = log_in(&mut client, TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::PRECONDITION_REQUIRED);
    let path = "/api/account/first-password";
    let response = replace_password(&mut client, path, NEW_PASSWORD).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let response = replace_password(&mut client, path, TEMPORARY_PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.body["new_recovery_code"].is_string());
    let response = log_in(&mut client, NEW_PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body["new_recovery_code"], json!(null));
    assert_eq!(response.body["has_saved_recovery_code"], false);
    client
        .send(Method::PUT, "/api/account/recovery-code/saved", json!(null))
        .await;
    let account = client.get("/api/account").await.body;
    assert_eq!(account["has_saved_recovery_code"], true);
}

#[sqlx::test]
async fn simultaneous_first_logins_do_not_wait_for_each_other(database: PgPool) {
    let registrations = (0..12).map(|number| {
        let database = database.clone();
        tokio::spawn(async move {
            TestClient::registered(database, &format!("learner{number}@example.com")).await;
        })
    });
    for registration in registrations.collect::<Vec<_>>() {
        registration.await.unwrap();
    }
}

#[sqlx::test]
async fn readable_content_is_encrypted_at_the_first_login(database: PgPool) {
    let email = EmailAddress::parse(EMAIL).unwrap();
    let password = Password::parse(FIRST_PASSWORD.to_owned()).unwrap();
    let password_hash = hash_password(password).await.unwrap();
    let origin = PasswordOrigin::ChosenByUser;
    let insertion = insert_user(&database, &email, &password_hash, origin).await;
    let UserInsertion::Inserted(user) = insertion.unwrap() else {
        panic!("the user should be new");
    };
    for title in ["Old secrets", "OLD SECRETS", "Other secrets"] {
        sqlx::query(
            r#"
            INSERT INTO subjects (id, user_id, title, summary, fingerprint)
            SELECT id, $1, convert_to(to_json($2::text)::text, 'UTF8'), '""', uuid_send(id)
            FROM gen_random_uuid() AS id
            "#,
        )
        .bind(user.id.0)
        .bind(title)
        .execute(&database)
        .await
        .unwrap();
    }
    sqlx::query(
        r#"
        INSERT INTO subject_suggestions
            (id, user_id, from_subject_id, kind, title, summary, fingerprint)
        SELECT gen_random_uuid(), user_id, id, 'explained_by', title, summary, uuid_send(id)
        FROM subjects
        "#,
    )
    .execute(&database)
    .await
    .unwrap();
    assert!(contains(&read_whole_database(&database).await, "secrets"));

    let mut client = TestClient::new(database.clone(), "unrestricted");
    let response = log_in(&mut client, FIRST_PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.body["new_recovery_code"].is_string());
    assert!(!contains(&read_whole_database(&database).await, "secrets"));
    assert_eq!(show_titles(&mut client).await.len(), 3);
    let response = log_in(&mut client, FIRST_PASSWORD).await;
    assert_eq!(response.body["new_recovery_code"], json!(null));
    assert_eq!(show_titles(&mut client).await.len(), 3);
}
