use std::sync::Arc;

use gpui::http_client::HttpClient;

use crate::cards::{ImageFetchError, PrintedCard, RemoteImageSource};

pub async fn fetch_printed(
    source: &RemoteImageSource,
    client: &Arc<dyn HttpClient>,
    name: &str,
) -> Result<PrintedCard, ImageFetchError> {
    let bytes = RemoteImageSource::get_bytes(client, &source.printed_url(name)).await?;
    serde_json::from_slice(&bytes).map_err(|source| ImageFetchError::Json { source })
}

// no test_usage necessary
