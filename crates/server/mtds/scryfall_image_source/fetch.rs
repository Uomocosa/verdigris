#[cfg(not(target_family = "wasm"))]
use serde_json::Value;

use crate::card_images;
use crate::card_images::{FetchedCardImage, ImageFetchError};

#[cfg(not(target_family = "wasm"))]
pub fn fetch(
    source: &card_images::ScryfallImageSource,
    name: &str,
) -> Result<FetchedCardImage, ImageFetchError> {
    let metadata = source.card_json("https://api.scryfall.com/cards/named", Some(name))?;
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
    let mut printed = card_images::ScryfallImageSource::printed_from(&metadata);
    printed.set_symbol_svg = source.set_symbol_svg(&metadata);

    let download = |url: &str, accept: &str| -> Result<Vec<u8>, ImageFetchError> {
        let client = source.http_client().ok_or(ImageFetchError::Unavailable)?;
        let response = client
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
        art_crop: download(url("art_crop")?, "image/jpeg,image/*;q=0.8")?,
    })
}

#[cfg(target_family = "wasm")]
pub fn fetch(
    _source: &card_images::ScryfallImageSource,
    name: &str,
) -> Result<FetchedCardImage, ImageFetchError> {
    Err(ImageFetchError::MissingImages {
        name: name.to_owned(),
    })
}

// no test_usage necessary
