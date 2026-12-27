use std::time::Duration;

use anyhow::Context;
use axum::http::{HeaderMap, header::CONTENT_TYPE};
use dom_smoothie::{Config, Readability, TextMode};
use encoding_rs::{Encoding, UTF_8};
use tokio::{sync::Semaphore, task::spawn_blocking, time::timeout};
use url::Url;

use super::source::{NewSource, SourceOrigin};
use crate::server::{
    application_error::{ApplicationError, ApplicationResult},
    configuration::NetworkAccess,
    limited_body::{BodyError, read_limited_body},
    public_network::create_http_client,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAXIMUM_PAGE_BYTES: usize = 2_000_000;
const MAXIMUM_ADDRESS_CHARACTERS: usize = 2_000;
const MAXIMUM_ELEMENTS: usize = 20_000;

static PAGE_READERS: Semaphore = Semaphore::const_new(2);

pub async fn read_webpage(url: Url) -> ApplicationResult<NewSource> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(ApplicationError::InvalidInput(
            "Use an address that starts with http:// or https://",
        ));
    }
    if url.as_str().len() > MAXIMUM_ADDRESS_CHARACTERS {
        return Err(ApplicationError::InvalidInput("This address is too long"));
    }
    let page = download_page(&url).await?;
    let permit = timeout(REQUEST_TIMEOUT, PAGE_READERS.acquire())
        .await
        .map_err(|_| ApplicationError::InvalidInput("Too many pages are being read, try later"))?
        .context("the page readers are closed")?;
    let page_url = url.clone();
    let source = spawn_blocking(move || {
        let _permit = permit;
        extract_article(&page, page_url)
    })
    .await
    .context("the page reader stopped unexpectedly")?
    .ok_or(ApplicationError::InvalidInput(
        "No readable text was found on this page",
    ))?;
    Ok(source)
}

async fn download_page(url: &Url) -> ApplicationResult<String> {
    let unreachable = |_| ApplicationError::InvalidInput("This page could not be opened");
    let client = create_http_client(url, NetworkAccess::PublicOnly, REQUEST_TIMEOUT)
        .map_err(|_| ApplicationError::InvalidInput("Only public pages can be added"))?;
    let response = client
        .get(url.clone())
        .header("User-Agent", "learning-application")
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(unreachable)?;

    let encoding = find_text_encoding(response.headers())?;
    let page = read_limited_body(response, MAXIMUM_PAGE_BYTES)
        .await
        .map_err(|error| match error {
            BodyError::TooLarge => ApplicationError::InvalidInput("This page is too large"),
            BodyError::Interrupted(error) => unreachable(error),
        })?;
    Ok(encoding.decode(&page).0.into_owned())
}

fn find_text_encoding(headers: &HeaderMap) -> ApplicationResult<&'static Encoding> {
    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("text/html")
        .to_lowercase();
    if !content_type.starts_with("text/") && !content_type.contains("html") {
        return Err(ApplicationError::InvalidInput(
            "Only web pages with text can be added",
        ));
    }
    let encoding = content_type
        .split_once("charset=")
        .and_then(|(_, label)| Encoding::for_label(label.trim_matches('"').as_bytes()));
    Ok(encoding.unwrap_or(UTF_8))
}

fn extract_article(page: &str, url: Url) -> Option<NewSource> {
    let configuration = Config {
        text_mode: TextMode::Formatted,
        max_elements_to_parse: MAXIMUM_ELEMENTS,
        ..Default::default()
    };
    let article = Readability::new(page, Some(url.as_str()), Some(configuration))
        .ok()?
        .parse()
        .ok()?;
    let content = article.text_content.trim().to_owned();
    (!content.is_empty()).then(|| NewSource {
        title: match article.title.trim() {
            "" => url.to_string(),
            title => title.to_owned(),
        },
        origin: SourceOrigin::Webpage { url },
        content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn article_text_is_extracted_without_markup() {
        let paragraph = "Entropy counts the possible arrangements of a system. ".repeat(20);
        let page = format!(
            "<html><head><title>Entropy</title></head><body><nav>Menu</nav>\
             <article><p>{paragraph}</p><p>{paragraph}</p></article></body></html>"
        );
        let url = Url::parse("https://example.com/entropy").unwrap();
        let source = extract_article(&page, url).unwrap();
        assert_eq!(source.title, "Entropy");
        assert!(source.content.contains("Entropy counts the possible"));
        assert!(!source.content.contains('<'));
    }
}
