use axum::http::{Method, StatusCode};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

#[sqlx::test]
async fn media_belongs_to_an_inquiry_of_the_user(database: PgPool) {
    let diagram = json!({
        "caption": "Why disorder grows",
        "boxes": ["Many arrangements", "Disorder"],
        "arrows": [
            { "from_box": 0, "to_box": 1, "label": "causes" },
            { "from_box": 0, "to_box": 9, "label": "nowhere" },
        ],
    });
    let answers = [entropy_lesson(), diagram].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let subject = client.get(&subject_path).await.body;
    let inquiry_path = format!(
        "/api/inquiries/{}",
        subject["inquiries"][0]["id"].as_str().unwrap()
    );

    let diagrams_path = format!("{inquiry_path}/diagrams");
    let response = client.send(Method::POST, &diagrams_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::CREATED);
    let videos_path = format!("{inquiry_path}/videos");
    let video = json!({ "url": "https://youtu.be/dQw4w9WgXcQ", "caption": "" });
    let response = client.send(Method::POST, &videos_path, video.clone()).await;
    assert_eq!(response.status, StatusCode::CREATED);
    let images_path = format!("{inquiry_path}/images");
    let not_an_image = client
        .send(
            Method::POST,
            &images_path,
            json!({ "caption": "", "image": "dGV4dA==" }),
        )
        .await;
    assert_eq!(not_an_image.status, StatusCode::UNPROCESSABLE_ENTITY);
    let image = client
        .send(
            Method::POST,
            &images_path,
            json!({ "caption": "Steam", "image": BASE64_STANDARD.encode(b"\x89PNG example") }),
        )
        .await;
    assert_eq!(image.status, StatusCode::CREATED);

    let media_path = format!("{subject_path}/media");
    let media = client.get(&media_path).await.body;
    assert_eq!(media[0]["content"]["kind"], "diagram");
    assert_eq!(media[0]["content"]["arrows"].as_array().unwrap().len(), 1);
    assert_eq!(media[1]["content"]["video_id"], "dQw4w9WgXcQ");
    assert_eq!(media[2]["content"]["format"], "png");

    let image_path = format!("/api/media/{}/image", media[2]["id"].as_str().unwrap());
    assert_eq!(client.get(&image_path).await.status, StatusCode::OK);
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    assert_eq!(
        stranger.get(&image_path).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(stranger.get(&media_path).await.body, json!([]));
    let response = stranger.send(Method::POST, &videos_path, video).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn images_with_a_question_reach_the_model_and_return_in_follow_ups(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let image = BASE64_STANDARD.encode(b"\x89PNG steam engine");
    let request = json!({ "title": "Entropy", "images": [image] });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    let inquiry_id = response.body["new_inquiry_id"].clone();
    let subject_path = format!(
        "/api/subjects/{}",
        response.body["subject_id"].as_str().unwrap()
    );
    let path = format!("{subject_path}/inquiries");
    let second_image = BASE64_STANDARD.encode(b"GIF89a diagram");
    let follow_up = json!({
        "question": "And here?",
        "parent_inquiry_id": inquiry_id,
        "images": [second_image],
    });
    let response = client.send(Method::POST, &path, follow_up).await;
    assert_eq!(response.status, StatusCode::CREATED);

    let requests = language_model.received_requests();
    let content = &requests[1]["messages"][1]["content"];
    let urls: Vec<_> = (0..2)
        .map(|index| content[index]["image_url"]["url"].as_str().unwrap())
        .collect();
    assert_eq!(urls[0], format!("data:image/png;base64,{image}"));
    assert_eq!(urls[1], format!("data:image/gif;base64,{second_image}"));
    let text = content[2]["text"].as_str().unwrap();
    assert!(text.contains("added 1 images to this question"));

    let media = client.get(&format!("{subject_path}/media")).await.body;
    assert_eq!(media[0]["inquiry_id"], inquiry_id);
    assert_eq!(media[0]["content"]["kind"], "question_image");
    let image_path = format!("/api/media/{}/image", media[0]["id"].as_str().unwrap());
    assert_eq!(client.get(&image_path).await.status, StatusCode::OK);

    for images in [
        vec!["bm90IGFuIGltYWdl"],
        vec!["not base64!"],
        vec![&image; 5],
    ] {
        let request = json!({ "question": "Why?", "parent_inquiry_id": null, "images": images });
        let response = client.send(Method::POST, &path, request).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test]
async fn video_searches_need_a_searching_model_and_may_find_nothing(database: PgPool) {
    let no_videos = json!({ "urls": ["https://example.com/entropy"] });
    let answers = [entropy_lesson(), no_videos].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    let connection_id = client
        .connect_language_model(&language_model.base_url)
        .await;
    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    let inquiry_id = response.body["new_inquiry_id"].as_str().unwrap();
    let path = format!("/api/inquiries/{inquiry_id}/video-searches");

    let refusal = client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(refusal.status, StatusCode::UNPROCESSABLE_ENTITY);
    let selection_path = format!("/api/language-models/{connection_id}/purposes/web_search");
    client.send(Method::PUT, &selection_path, json!(null)).await;
    let result = client.send(Method::POST, &path, json!(null)).await;
    assert_eq!(result.body, json!({ "found_count": 0 }));

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::POST, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}
