use std::time::Duration;

use anyhow::Context;
use dom_smoothie::{Config, Readability, TextMode};
use tokio::task::spawn_blocking;
use url::Url;

use super::source::{NewSource, SourceOrigin};
use crate::server::{
    application_error::{ApplicationError, ApplicationResult},
    configuration::NetworkAccess,
    public_network::create_http_client,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAXIMUM_PAGE_BYTES: usize = 5_000_000;

pub async fn read_webpage(url: Url) -> ApplicationResult<NewSource> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(ApplicationError::InvalidInput(
            "Use an address that starts with http:// or https://",
        ));
    }
    let page = download_page(&url).await?;
    let page_url = url.clone();
    let source = spawn_blocking(move || extract_article(&page, page_url))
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
    let mut response = client
        .get(url.clone())
        .header("User-Agent", "graph-learning")
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(unreachable)?;

    let mut page = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
        page.extend_from_slice(&chunk);
        if page.len() > MAXIMUM_PAGE_BYTES {
            return Err(ApplicationError::InvalidInput("This page is too large"));
        }
    }
    Ok(String::from_utf8_lossy(&page).into_owned())
}

fn extract_article(page: &str, url: Url) -> Option<NewSource> {
    let configuration = Config {
        text_mode: TextMode::Formatted,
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
