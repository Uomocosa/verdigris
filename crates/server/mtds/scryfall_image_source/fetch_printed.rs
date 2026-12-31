#[cfg(not(target_family = "wasm"))]
use serde_json::Value;

use crate::card_images;
use crate::card_images::{FetchedCardImage, ImageFetchError};

#[cfg(not(target_family = "wasm"))]
pub fn fetch_printed(
    source: &card_images::ScryfallImageSource,
    _name: &str,
    id: &str,
) -> Result<FetchedCardImage, ImageFetchError> {
    let url = format!("https://api.scryfall.com/cards/{id}");
    let metadata = source.card_json(&url, None)?;
    let mut printed = card_images::ScryfallImageSource::printed_from(&metadata);
    printed.set_symbol_svg = source.set_symbol_svg(&metadata);
    let face = metadata.get("card_faces").and_then(|faces| faces.get(0));
    let artist = metadata
        .get("artist")
        .or_else(|| face.and_then(|card_face| card_face.get("artist")))
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(FetchedCardImage {
        id: metadata.get("id").and_then(Value::as_str).unwrap_or(id).to_owned(),
        artist,
        printed: Some(printed),
        art_crop: Vec::new(),
    })
}

#[cfg(target_family = "wasm")]
pub fn fetch_printed(
    _source: &card_images::ScryfallImageSource,
    name: &str,
    _id: &str,
) -> Result<FetchedCardImage, ImageFetchError> {
    Err(ImageFetchError::MissingImages {
        name: name.to_owned(),
    })
}

// no test_usage necessary
