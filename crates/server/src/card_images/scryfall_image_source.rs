#[cfg(not(target_family = "wasm"))]
use std::collections::BTreeMap;
#[cfg(not(target_family = "wasm"))]
use std::sync::{Mutex, OnceLock};
#[cfg(not(target_family = "wasm"))]
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
#[cfg(not(target_family = "wasm"))]
use reqwest::blocking::Client;
use serde_json::Value;

use crate::card_images;
use crate::card_images::traits::image_source::ImageSource;

pub struct ScryfallImageSource {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) client: OnceLock<Option<Client>>,
    #[cfg(not(target_family = "wasm"))]
    pub(crate) user_agent: String,
    #[cfg(not(target_family = "wasm"))]
    pub(crate) set_icons: Mutex<BTreeMap<String, Option<String>>>,
}

impl ScryfallImageSource {
    #[must_use]
    pub fn try_new() -> Option<Self> {
        #[cfg(target_family = "wasm")]
        let source = None;
        #[cfg(not(target_family = "wasm"))]
        let source = {
            let user_agent = format!("verdigris/{}", env!("CARGO_PKG_VERSION"));
            Some(Self {
                client: OnceLock::new(),
                user_agent,
                set_icons: Mutex::new(BTreeMap::new()),
            })
        };
        source
    }
}

#[rustfmt::skip]
impl ImageSource for ScryfallImageSource {
    fn fetch(&self, name: &str) -> Result<card_images::FetchedCardImage, card_images::ImageFetchError> { self.fetch(name) }
    fn fetch_printed(&self, name: &str, id: &str) -> Result<card_images::FetchedCardImage, card_images::ImageFetchError> { self.fetch_printed(name, id) }
}

#[atomic_delegates]
impl ScryfallImageSource {
    pub fn fetch(
        &self,
        name: &str,
    ) -> Result<card_images::FetchedCardImage, card_images::ImageFetchError> {
    }

    pub fn fetch_printed(
        &self,
        name: &str,
        id: &str,
    ) -> Result<card_images::FetchedCardImage, card_images::ImageFetchError> {
    }
}

#[atomic_delegates]
impl ScryfallImageSource {
    pub(crate) fn card_json(
        &self,
        url: &str,
        exact: Option<&str>,
    ) -> Result<Value, card_images::ImageFetchError> {
    }

    #[must_use]
    pub(crate) fn printed_from(metadata: &Value) -> card_images::PrintedCard {}

    #[must_use]
    pub(crate) fn set_symbol_svg(&self, metadata: &Value) -> Option<String> {}
}

impl ScryfallImageSource {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn http_client(&self) -> Option<&Client> {
        let built = self
            .client
            .get_or_init(|| Client::builder().timeout(Duration::from_secs(10)).build().ok());
        built.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::card_images::ScryfallImageSource;

    #[test]
    fn test_usage() {
        let source = ScryfallImageSource::try_new().unwrap();
        assert!(source.user_agent.starts_with("verdigris/"));
    }
}
