#[cfg(not(target_family = "wasm"))]
use std::collections::BTreeMap;
#[cfg(not(target_family = "wasm"))]
use std::sync::Mutex;
#[cfg(not(target_family = "wasm"))]
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
#[cfg(not(target_family = "wasm"))]
use reqwest::blocking::Client;
use serde_json::Value;

use crate::cards;
use crate::cards::traits::image_source::ImageSource;

pub struct ScryfallImageSource {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) client: Client,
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
            let client = Client::builder().timeout(Duration::from_secs(10)).build().ok()?;
            let user_agent = format!("verdigris/{}", env!("CARGO_PKG_VERSION"));
            Some(Self {
                client,
                user_agent,
                set_icons: Mutex::new(BTreeMap::new()),
            })
        };
        source
    }
}

#[rustfmt::skip]
impl ImageSource for ScryfallImageSource {
    fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> { self.fetch(name) }
    fn fetch_printed(&self, name: &str, id: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> { self.fetch_printed(name, id) }
}

#[atomic_delegates]
impl ScryfallImageSource {
    pub fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {}

    pub fn fetch_printed(
        &self,
        name: &str,
        id: &str,
    ) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
    }
}

#[atomic_delegates]
impl ScryfallImageSource {
    pub(crate) fn card_json(
        &self,
        url: &str,
        exact: Option<&str>,
    ) -> Result<Value, cards::ImageFetchError> {
    }

    #[must_use]
    pub(crate) fn printed_from(metadata: &Value) -> cards::PrintedCard {}

    #[must_use]
    pub(crate) fn set_symbol_svg(&self, metadata: &Value) -> Option<String> {}
}

#[cfg(test)]
mod tests {
    use crate::cards::ScryfallImageSource;

    #[test]
    fn test_usage() {
        let source = ScryfallImageSource::try_new().unwrap();
        assert!(source.user_agent.starts_with("verdigris/"));
    }
}
