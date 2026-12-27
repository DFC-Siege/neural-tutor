use std::time::Duration;

use serde::Deserialize;
use serde_json::Deserializer;
use url::Url;

use super::video::YoutubeVideoId;
use crate::server::{
    configuration::NetworkAccess, limited_body::read_limited_body,
    public_network::create_http_client,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAXIMUM_PAGE_BYTES: usize = 5_000_000;
const EMBEDDING_ALLOWED: &str = "\"playableInEmbed\":true";
const DETAILS_START: &str = "\"videoDetails\":";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoDetails {
    pub title: String,
    pub author: String,
    pub short_description: String,
    pub length_seconds: String,
    pub view_count: String,
}

pub async fn find_video_details(video_id: &YoutubeVideoId) -> Option<VideoDetails> {
    let url = Url::parse(&video_id.watch_address()).ok()?;
    let client = create_http_client(&url, NetworkAccess::PublicOnly, REQUEST_TIMEOUT).ok()?;
    let response = client
        .get(url)
        .header("User-Agent", "learning-application")
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let page = read_limited_body(response, MAXIMUM_PAGE_BYTES).await.ok()?;
    read_video_details(&String::from_utf8_lossy(&page))
}

fn read_video_details(page: &str) -> Option<VideoDetails> {
    if !page.contains(EMBEDDING_ALLOWED) {
        return None;
    }
    let (_, details) = page.split_once(DETAILS_START)?;
    Deserializer::from_str(details)
        .into_iter::<VideoDetails>()
        .next()?
        .ok()
}

impl VideoDetails {
    pub fn length_in_minutes(&self) -> u64 {
        self.length_seconds
            .parse::<u64>()
            .unwrap_or_default()
            .div_ceil(60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_are_read_from_the_page_of_a_video() {
        let page = r#"<script>var x = {"playableInEmbed":true,"videoDetails":{"videoId":"a",
            "title":"Entropy \"explained\"","lengthSeconds":"779","author":"Teacher","isLive":false,
            "shortDescription":"Why?\nBecause {so}.","viewCount":"12"},"other":1};</script>"#;
        let details = read_video_details(page).unwrap();
        assert_eq!(details.title, "Entropy \"explained\"");
        assert_eq!(details.short_description, "Why?\nBecause {so}.");
        assert_eq!(details.length_in_minutes(), 13);
        let blocked_page = page.replace("Embed\":true", "Embed\":false");
        assert!(read_video_details(&blocked_page).is_none());
    }
}
