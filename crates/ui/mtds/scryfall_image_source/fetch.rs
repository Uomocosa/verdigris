use serde_json::Value;

use crate::cards;
use crate::cards::{FetchedCardImage, ImageFetchError};

pub fn fetch(
    source: &cards::ScryfallImageSource,
    name: &str,
) -> Result<FetchedCardImage, ImageFetchError> {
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
    let face = metadata.get("card_faces").and_then(|faces| faces.get(0));
    let images = metadata
        .get("image_uris")
        .or_else(|| face.and_then(|card_face| card_face.get("image_uris")))
        .ok_or_else(|| ImageFetchError::MissingImages {
            name: name.to_owned(),
        })?;
    let id = metadata.get("id").and_then(Value::as_str).ok_or_else(|| {
        ImageFetchError::MissingImages {
            name: name.to_owned(),
        }
    })?;
    let artist = metadata
        .get("artist")
        .or_else(|| face.and_then(|card_face| card_face.get("artist")))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut printed = cards::ScryfallImageSource::printed_from(&metadata);
    printed.set_symbol_svg = source.set_symbol_svg(&metadata);

    let download = |url: &str, accept: &str| -> Result<Vec<u8>, ImageFetchError> {
        let response = source
            .client
            .get(url)
            .header("User-Agent", &source.user_agent)
            .header("Accept", accept)
            .send()
            .map_err(|source| ImageFetchError::Request { source })?;
        let status = response.status();
        if !status.is_success() {
            return Err(ImageFetchError::Status {
                status: status.as_u16(),
                retry_after_secs: None,
            });
        }
        let bytes = response.bytes().map_err(|source| ImageFetchError::Request { source })?;
        Ok(bytes.to_vec())
    };
    let url = |key: &str| {
        images.get(key).and_then(Value::as_str).ok_or_else(|| ImageFetchError::MissingImages {
            name: name.to_owned(),
        })
    };

    Ok(FetchedCardImage {
        id: id.to_owned(),
        artist,
        printed: Some(printed),
        normal: download(url("normal")?, "image/jpeg,image/*;q=0.8")?,
        art_crop: download(url("art_crop")?, "image/jpeg,image/*;q=0.8")?,
    })
}

// no test_usage necessary
