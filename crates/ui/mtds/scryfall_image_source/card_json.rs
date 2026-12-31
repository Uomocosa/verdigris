use serde_json::Value;

use crate::cards::{ImageFetchError, ScryfallImageSource};

#[cfg(not(target_family = "wasm"))]
pub fn card_json(
    source: &ScryfallImageSource,
    url: &str,
    exact: Option<&str>,
) -> Result<Value, ImageFetchError> {
    let mut request = source
        .client
        .get(url)
        .header("User-Agent", &source.user_agent)
        .header("Accept", "application/json");
    if let Some(exact) = exact {
        request = request.query(&[("exact", exact)]);
    }
    let response = request.send().map_err(|source| ImageFetchError::Request { source })?;
    let status = response.status();
    if !status.is_success() {
        let retry_after_secs = response
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());
        return Err(ImageFetchError::Status {
            status: status.as_u16(),
            retry_after_secs,
        });
    }
    let body = response.text().map_err(|source| ImageFetchError::Request { source })?;
    serde_json::from_str(&body).map_err(|source| ImageFetchError::Json { source })
}

#[cfg(target_family = "wasm")]
pub fn card_json(
    _source: &ScryfallImageSource,
    url: &str,
    _exact: Option<&str>,
) -> Result<Value, ImageFetchError> {
    Err(ImageFetchError::MissingImages {
        name: url.to_owned(),
    })
}

// no test_usage necessary
