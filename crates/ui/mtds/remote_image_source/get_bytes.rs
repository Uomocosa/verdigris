use std::sync::Arc;

use futures::AsyncReadExt as _;

use crate::cards;

pub async fn get_bytes(
    client: &Arc<dyn gpui::http_client::HttpClient>,
    url: &str,
) -> Result<Vec<u8>, cards::ImageFetchError> {
    let mut response = client
        .get(url, ().into(), true)
        .await
        .map_err(|_error| cards::ImageFetchError::Unavailable)?;
    let status = response.status();
    if status.as_u16() == 202 || !status.is_success() {
        let retry_after_secs = response
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());
        return Err(cards::ImageFetchError::Status {
            status: status.as_u16(),
            retry_after_secs,
        });
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .read_to_end(&mut bytes)
        .await
        .map_err(|_error| cards::ImageFetchError::Unavailable)?;
    Ok(bytes)
}

// no test_usage necessary
