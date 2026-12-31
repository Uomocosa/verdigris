use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use gpui::http_client::HttpClient;

use crate::cards;

#[derive(Clone, Deref)]
pub struct RemoteImageSource(pub String);

impl RemoteImageSource {
    #[must_use]
    pub const fn with_base_url(base_url: String) -> Self {
        Self(base_url)
    }

    #[must_use]
    pub fn relative() -> Self {
        Self::with_base_url("cards/by-name/".to_owned())
    }
}

#[atomic_delegates]
impl RemoteImageSource {
    #[must_use]
    pub fn picture_url(&self, name: &str) -> String {}

    #[must_use]
    pub fn encoded_name(name: &str) -> String {}

    pub async fn get_bytes(
        client: &Arc<dyn HttpClient>,
        url: &str,
    ) -> Result<Vec<u8>, cards::ImageFetchError> {
    }

    pub async fn fetch_printed(
        &self,
        client: &Arc<dyn HttpClient>,
        name: &str,
    ) -> Result<cards::PrintedCard, cards::ImageFetchError> {
    }
}

#[rustfmt::skip]
impl RemoteImageSource {
    #[must_use] pub fn printed_url(&self, name: &str) -> String { format!("{}/printed", self.picture_url(name)) }
    pub async fn fetch_picture(&self, client: &Arc<dyn HttpClient>, name: &str) -> Result<Vec<u8>, cards::ImageFetchError> { Self::get_bytes(client, &self.picture_url(name)).await }
}

#[cfg(test)]
mod tests {
    use crate::cards::RemoteImageSource;

    #[test]
    fn test_usage() {
        let source = RemoteImageSource::relative();
        assert_eq!(
            source.picture_url("Grizzly Bears"),
            "cards/by-name/Grizzly%20Bears"
        );
        assert_eq!(
            source.printed_url("Grizzly Bears"),
            "cards/by-name/Grizzly%20Bears/printed"
        );
        assert_eq!(
            RemoteImageSource::encoded_name("Fire // Ice"),
            "Fire%20%2F%2F%20Ice"
        );
        assert_eq!(
            RemoteImageSource::encoded_name("Jace, the Mind Sculptor"),
            "Jace%2C%20the%20Mind%20Sculptor"
        );
    }
}
