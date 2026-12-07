use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::CasebookError;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct VideoId(String);

impl TryFrom<&str> for VideoId {
    type Error = CasebookError;

    fn try_from(url: &str) -> Result<Self, Self::Error> {
        let Some(id) = Self::id_from_channel_url(url) else {
            return Err(CasebookError::InvalidVideoUrl {
                url: url.to_owned(),
            });
        };
        Ok(Self(id))
    }
}

#[atomic_delegates]
impl VideoId {
    pub(crate) fn id_from_channel_url(url: &str) -> Option<String> {}
}

#[cfg(test)]
mod tests {
    use super::VideoId;
    use crate::CasebookError;

    #[test]
    fn test_usage() {
        let id = VideoId::try_from("https://www.youtube.com/shorts/wCQObQeRedQ").unwrap();
        assert_eq!(*id, "wCQObQeRedQ");
    }

    #[test]
    fn accepts_shorts_watch_and_short_urls() {
        for (url, expected) in [
            ("https://www.youtube.com/shorts/abc123_-XYZ", "abc123_-XYZ"),
            ("https://www.youtube.com/watch?v=abc123_-XYZ", "abc123_-XYZ"),
            ("https://youtu.be/abc123_-XYZ?feature=share", "abc123_-XYZ"),
        ] {
            assert_eq!(*VideoId::try_from(url).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_urls_without_an_id() {
        for url in [
            "https://www.youtube.com/@attackoncardboard/shorts",
            "https://www.youtube.com/shorts/",
            "not a url",
        ] {
            let error = VideoId::try_from(url).unwrap_err();
            assert!(matches!(error, CasebookError::InvalidVideoUrl { .. }));
        }
    }
}
