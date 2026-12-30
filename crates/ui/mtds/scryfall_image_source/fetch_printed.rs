use serde_json::Value;

use crate::cards;
use crate::cards::{ImageFetchError, PrintedCard};

pub fn fetch_printed(
    source: &cards::ScryfallImageSource,
    name: &str,
) -> Result<PrintedCard, ImageFetchError> {
    let response = source
        .client
        .get("https://api.scryfall.com/cards/named")
        .query(&[("exact", name)])
        .header("User-Agent", &source.user_agent)
        .header("Accept", "application/json")
        .send()
        .map_err(|source| ImageFetchError::Request { source })?;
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
    let metadata: Value =
        serde_json::from_str(&body).map_err(|source| ImageFetchError::Json { source })?;
    let mut printed = cards::ScryfallImageSource::printed_from(&metadata);
    printed.set_symbol_svg = source.set_symbol_svg(&metadata);
    Ok(printed)
}

// no test_usage necessary
