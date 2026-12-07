use std::time::Duration;

use atomic_delegate_macros::atomic_delegates;
use reqwest::blocking::Client;

use crate::cards;
use crate::cards::traits::image_source::ImageSource;

pub struct ScryfallImageSource {
    pub(crate) client: Client,
    pub(crate) user_agent: String,
}

impl ScryfallImageSource {
    #[must_use]
    pub fn try_new() -> Option<Self> {
        let client = Client::builder().timeout(Duration::from_secs(10)).build().ok()?;
        let user_agent = format!("verdigris/{}", env!("CARGO_PKG_VERSION"));
        Some(Self { client, user_agent })
    }
}

#[rustfmt::skip]
impl ImageSource for ScryfallImageSource {
    fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> { self.fetch(name) }
}

#[atomic_delegates]
impl ScryfallImageSource {
    pub fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {}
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
