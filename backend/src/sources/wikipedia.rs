use std::time::Duration;

use anyhow::Context;
use serde::Deserialize;
use url::Url;

use super::source::{NewSource, SourceOrigin};
use crate::server::{configuration::NetworkAccess, public_network::create_http_client};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Deserialize)]
struct SearchResponse {
    query: Option<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Page {
    title: String,
    extract: String,
    fullurl: Url,
}

pub async fn find_wikipedia_article(
    language: &str,
    search_text: &str,
) -> anyhow::Result<Option<NewSource>> {
    let url = Url::parse_with_params(
        &format!("https://{language}.wikipedia.org/w/api.php"),
        [
            ("action", "query"),
            ("generator", "search"),
            ("gsrsearch", search_text),
            ("gsrlimit", "1"),
            ("prop", "extracts|info"),
            ("explaintext", "1"),
            ("inprop", "url"),
            ("format", "json"),
            ("formatversion", "2"),
        ],
    )
    .context("the Wikipedia address is invalid")?;

    let response: SearchResponse =
        create_http_client(&url, NetworkAccess::PublicOnly, REQUEST_TIMEOUT)?
            .get(url)
            .header("User-Agent", "learning-application")
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

    let page = response
        .query
        .and_then(|result| result.pages.into_iter().next())
        .filter(|page| !page.extract.trim().is_empty());
    Ok(page.map(|page| NewSource {
        title: page.title,
        origin: SourceOrigin::Wikipedia { url: page.fullurl },
        content: page.extract,
    }))
}
