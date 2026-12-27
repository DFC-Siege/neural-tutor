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
    let inquiry_id = response.body["new_lesson"]["inquiry_id"].clone();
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
    let inquiry_id = response.body["new_lesson"]["inquiry_id"].as_str().unwrap();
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

#[sqlx::test]
async fn a_new_subject_tells_whether_a_video_would_help(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["video_would_help"] = json!(true);
    let language_model = FakeLanguageModel::answering_in_turn(vec![lesson.to_string()]).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let request = json!({ "title": "Entropy" });
    let introduction = client
        .send(Method::POST, "/api/subjects", request.clone())
        .await;
    assert_eq!(introduction.body["new_lesson"]["video_would_help"], true);
    let repetition = client.send(Method::POST, "/api/subjects", request).await;
    assert_eq!(repetition.body["new_lesson"], json!(null));
}

#[sqlx::test]
async fn files_with_a_question_reach_the_model_and_can_be_forgotten(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let file = json!({ "name": "steam.py", "text": "def boil():\n    return 'steam'\n" });
    let request = json!({ "title": "Entropy", "files": [file, file] });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    let inquiry_id = response.body["new_lesson"]["inquiry_id"].clone();
    let subject_path = format!(
        "/api/subjects/{}",
        response.body["subject_id"].as_str().unwrap()
    );
    let path = format!("{subject_path}/inquiries");
    let follow_up = json!({ "question": "And here?", "parent_inquiry_id": inquiry_id });
    client.send(Method::POST, &path, follow_up).await;
    let repeated = json!({ "question": "Again?", "parent_inquiry_id": null, "files": [file] });
    let response = client.send(Method::POST, &path, repeated).await;
    assert_eq!(response.status, StatusCode::CREATED);

    let requests = language_model.received_requests();
    let messages: Vec<_> = requests
        .iter()
        .map(|request| request["messages"][1]["content"].as_str().unwrap())
        .collect();
    assert!(messages[0].contains("[1] steam.py: def boil():\n    return 'steam'"));
    assert!(messages[0].contains("attached to this question: steam.py."));
    assert!(messages[1].contains("[1] steam.py: def boil():\n    return 'steam'"));
    assert!(messages[1].contains("previous inquiries: steam.py."));

    let sources_path = format!("{subject_path}/sources");
    let media_path = format!("{subject_path}/media");
    let media = client.get(&media_path).await.body;
    assert_eq!(media.as_array().unwrap().len(), 2);
    assert_eq!(media[0]["caption"], "steam.py");
    assert_eq!(media[0]["content"]["kind"], "question_file");
    for (index, remaining_sources) in [(0, 1), (1, 0)] {
        let media_path = format!("/api/media/{}", media[index]["id"].as_str().unwrap());
        client.send(Method::DELETE, &media_path, json!({})).await;
        let sources = client.get(&sources_path).await.body;
        assert_eq!(sources.as_array().unwrap().len(), remaining_sources);
    }
    assert_eq!(count_passages(&database).await, 0);

    let empty_file = json!({ "name": "empty.txt", "text": " \n" });
    for files in [vec![&empty_file], vec![&file; 5]] {
        let request = json!({ "question": "Why?", "parent_inquiry_id": null, "files": files });
        let response = client.send(Method::POST, &path, request).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let request = json!({ "question": "Once more?", "parent_inquiry_id": null, "files": [file] });
    client.send(Method::POST, &path, request).await;
    assert_eq!(count_passages(&database).await, 1);
    client.send(Method::DELETE, &subject_path, json!({})).await;
    assert_eq!(count_passages(&database).await, 0);
}

#[sqlx::test]
async fn only_quoted_parts_of_a_removed_file_stay_until_the_subject_is_deleted(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["explanation"] = json!("Steam pushes [1].");
    lesson["citations"] = json!([{ "passage_number": 1, "quote": "steam pushes the piston" }]);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let text = format!("steam pushes the piston\n{}", "other words\n".repeat(200));
    let file = json!({ "name": "steam.txt", "text": text });
    let request = json!({ "title": "Entropy", "files": [file] });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    let subject_path = format!(
        "/api/subjects/{}",
        response.body["subject_id"].as_str().unwrap()
    );
    let passage_count = count_passages(&database).await;
    assert!(passage_count > 1);

    let sources = client.get(&format!("{subject_path}/sources")).await.body;
    let source_path = format!(
        "{subject_path}/sources/{}",
        sources[0]["id"].as_str().unwrap()
    );
    client.send(Method::DELETE, &source_path, json!({})).await;
    let media = client.get(&format!("{subject_path}/media")).await.body;
    assert_eq!(media, json!([]));
    assert_eq!(count_passages(&database).await, 1);

    let request = json!({ "question": "Again?", "parent_inquiry_id": null, "files": [file] });
    let path = format!("{subject_path}/inquiries");
    client.send(Method::POST, &path, request).await;
    assert_eq!(count_passages(&database).await, passage_count + 1);
    client.send(Method::DELETE, &subject_path, json!({})).await;
    assert_eq!(count_passages(&database).await, 0);
}

async fn count_passages(database: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM source_passages")
        .fetch_one(database)
        .await
        .unwrap()
}
