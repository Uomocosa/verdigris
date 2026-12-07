use std::path::Path;

use atomic_delegate_macros::atomic_delegates;
use serde::Deserialize;

use crate::CasebookError;
use crate::fetch;
use crate::listing;
use crate::videos;

#[derive(Debug, Deserialize)]
pub struct VideosFile {
    #[serde(default)]
    pub max_comments: usize,
    #[serde(default, rename = "video")]
    pub videos: Vec<videos::VideoEntry>,
}

impl TryFrom<&str> for VideosFile {
    type Error = CasebookError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let videos: Self = toml::from_str(text)?;
        videos.validate()?;
        Ok(videos)
    }
}

#[atomic_delegates]
impl VideosFile {
    pub fn status_for(
        &self,
        short: &listing::ChannelShort,
        tests_dir: &Path,
    ) -> Result<listing::Status, CasebookError> {
    }

    pub fn fetch(
        &self,
        name: Option<&videos::VideoName>,
        force: bool,
        downloads_dir: &Path,
    ) -> Result<Vec<fetch::Outcome>, CasebookError> {
    }
}

#[atomic_delegates]
impl VideosFile {
    pub(crate) fn validate(&self) -> Result<(), CasebookError> {}
}

#[cfg(test)]
mod tests {
    use crate::VideosFile;

    #[test]
    fn test_usage() {
        let videos = VideosFile::try_from(
            "max_comments = 50\n\
             [[video]]\n\
             name = \"lightning_bolt\"\n\
             url = \"https://www.youtube.com/shorts/wCQObQeRedQ\"\n",
        )
        .unwrap();
        assert_eq!(videos.max_comments, 50);
        assert_eq!(videos.videos.len(), 1);
    }
}
