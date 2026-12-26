use serde::{Deserialize, Serialize};
use url::Url;

const VIDEO_ID_CHARACTERS: usize = 11;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct YoutubeVideoId(String);

impl YoutubeVideoId {
    pub fn watch_address(&self) -> String {
        format!("https://www.youtube.com/watch?v={}", self.0)
    }

    pub fn parse(address: &str) -> Option<Self> {
        let url = Url::parse(address.trim()).ok()?;
        let mut path_segments = url.path_segments()?;
        let video_id = match url.host_str()? {
            "youtu.be" => path_segments.next()?.to_owned(),
            "youtube.com" | "www.youtube.com" | "m.youtube.com" => match path_segments.next()? {
                "watch" => url
                    .query_pairs()
                    .find(|(name, _)| name == "v")?
                    .1
                    .into_owned(),
                "shorts" | "embed" | "live" => path_segments.next()?.to_owned(),
                _ => return None,
            },
            _ => return None,
        };
        let is_valid = video_id.len() == VIDEO_ID_CHARACTERS
            && video_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
        is_valid.then_some(Self(video_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_youtube_videos_are_accepted() {
        let video_id = Some(YoutubeVideoId("dQw4w9WgXcQ".to_owned()));
        for address in [
            "https://www.youtube.com/watch?t=3&v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?si=x",
            "https://youtube.com/shorts/dQw4w9WgXcQ",
        ] {
            assert_eq!(YoutubeVideoId::parse(address), video_id);
        }
        for address in [
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/..%2Fescape",
            "javascript:alert(1)",
        ] {
            assert_eq!(YoutubeVideoId::parse(address), None);
        }
    }
}
