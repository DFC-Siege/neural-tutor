use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{delete, get, post},
};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize};

use super::{
    diagram::draw_diagram,
    media_item::{
        MediaId, MediaInsertion, MediaItem, NewMediaContent, delete_media, find_image,
        find_media_of_subject, insert_media,
    },
    video::YoutubeVideoId,
    video_search::add_explaining_videos,
};
use crate::{
    accounts::{authenticated_user::AuthenticatedUser, user::UserId},
    knowledge_graph::subject::SubjectId,
    learning::{image_format::ImageFormat, inquiry::InquiryId},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_REQUEST_BYTES: usize = 11_000_000;

#[derive(Deserialize)]
struct ImageRequest {
    caption: String,
    image: String,
}

#[derive(Deserialize)]
struct VideoRequest {
    url: String,
    caption: String,
}

#[derive(Serialize)]
struct VideoSearchResult {
    found_count: usize,
}

pub fn media_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/subjects/{subject_id}/media", get(show_media))
        .route("/inquiries/{inquiry_id}/diagrams", post(add_diagram))
        .route("/inquiries/{inquiry_id}/videos", post(add_video))
        .route(
            "/inquiries/{inquiry_id}/video-searches",
            post(search_videos),
        )
        .route(
            "/inquiries/{inquiry_id}/images",
            post(add_image).layer(DefaultBodyLimit::max(MAXIMUM_REQUEST_BYTES)),
        )
        .route("/media/{media_id}", delete(remove_media))
        .route("/media/{media_id}/image", get(show_image))
}

async fn show_media(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<Vec<MediaItem>>> {
    let user_id = authenticated_user.user_id;
    let media = find_media_of_subject(&state.database, user_id, subject_id).await?;
    Ok(Json(media))
}

async fn add_diagram(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let drawing = draw_diagram(&state, user_id, inquiry_id).await?;
    let content = NewMediaContent::Diagram(drawing.diagram);
    save_media(&state, user_id, inquiry_id, &drawing.caption, content).await
}

async fn add_video(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
    Json(request): Json<VideoRequest>,
) -> ApplicationResult<StatusCode> {
    let video_id = YoutubeVideoId::parse(&request.url).ok_or(ApplicationError::InvalidInput(
        "Use the address of a YouTube video",
    ))?;
    let content = NewMediaContent::YoutubeVideo { video_id };
    let user_id = authenticated_user.user_id;
    save_media(&state, user_id, inquiry_id, &request.caption, content).await
}

async fn search_videos(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<Json<VideoSearchResult>> {
    let user_id = authenticated_user.user_id;
    let found_count = add_explaining_videos(&state, user_id, inquiry_id).await?;
    Ok(Json(VideoSearchResult { found_count }))
}

async fn add_image(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
    Json(request): Json<ImageRequest>,
) -> ApplicationResult<StatusCode> {
    let unusable = ApplicationError::InvalidInput("Use a PNG, JPEG, GIF or WebP image");
    let Ok(data) = BASE64_STANDARD.decode(&request.image) else {
        return Err(unusable);
    };
    let format = ImageFormat::detect(&data).ok_or(unusable)?;
    let content = NewMediaContent::Image { format, data };
    let user_id = authenticated_user.user_id;
    save_media(&state, user_id, inquiry_id, &request.caption, content).await
}

async fn save_media(
    state: &ApplicationState,
    user_id: UserId,
    inquiry_id: InquiryId,
    caption: &str,
    content: NewMediaContent,
) -> ApplicationResult<StatusCode> {
    match insert_media(&state.database, user_id, inquiry_id, caption, content).await? {
        MediaInsertion::Inserted => Ok(StatusCode::CREATED),
        MediaInsertion::InquiryNotFound => Err(ApplicationError::NotFound),
    }
}

async fn show_image(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(media_id): Path<MediaId>,
) -> ApplicationResult<impl IntoResponse> {
    let image = find_image(&state.database, authenticated_user.user_id, media_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let headers = [
        (header::CONTENT_TYPE, image.format.content_type()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, max-age=86400"),
    ];
    Ok((headers, image.data))
}

async fn remove_media(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(media_id): Path<MediaId>,
) -> ApplicationResult<StatusCode> {
    delete_media(&state.database, authenticated_user.user_id, media_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
