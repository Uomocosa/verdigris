use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use reqwest::blocking::Client;
use serde_json::Value;

use crate::cards;
use crate::cards::traits::image_source::ImageSource;

pub struct ScryfallImageSource {
    pub(crate) client: Client,
    pub(crate) user_agent: String,
    pub(crate) set_icons: Mutex<BTreeMap<String, Option<String>>>,
}

impl ScryfallImageSource {
    #[must_use]
    pub fn try_new() -> Option<Self> {
        let client = Client::builder().timeout(Duration::from_secs(10)).build().ok()?;
        let user_agent = format!("verdigris/{}", env!("CARGO_PKG_VERSION"));
        Some(Self {
            client,
            user_agent,
            set_icons: Mutex::new(BTreeMap::new()),
        })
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
