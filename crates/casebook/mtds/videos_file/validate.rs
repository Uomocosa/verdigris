use std::collections::HashSet;

use crate::CasebookError;
use crate::VideosFile;
use crate::videos;

pub fn validate(videos: &VideosFile) -> Result<(), CasebookError> {
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    for entry in &videos.videos {
        if !names.insert(entry.name.to_string()) {
            return Err(CasebookError::DuplicateVideoName {
                name: entry.name.to_string(),
            });
        }
        let id = videos::VideoId::try_from(entry.url.as_str())?;
        if !ids.insert(id.to_string()) {
            return Err(CasebookError::DuplicateVideoId { id: id.to_string() });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate;
    use crate::CasebookError;
    use crate::VideosFile;

    #[test]
    fn test_usage() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"lightning_bolt\"\nurl = \"https://www.youtube.com/shorts/wCQObQeRedQ\"\n",
        )
        .unwrap();
        assert!(validate(&videos).is_ok());
    }

    #[test]
    fn rejects_duplicate_names() {
        let error = VideosFile::try_from(
            "[[video]]\nname = \"same\"\nurl = \"https://www.youtube.com/shorts/aaaaaaaaaaa\"\n\
             [[video]]\nname = \"same\"\nurl = \"https://www.youtube.com/shorts/bbbbbbbbbbb\"\n",
        )
        .unwrap_err();
        assert!(matches!(error, CasebookError::DuplicateVideoName { .. }));
    }

    #[test]
    fn rejects_duplicate_ids() {
        let error = VideosFile::try_from(
            "[[video]]\nname = \"first\"\nurl = \"https://youtu.be/aaaaaaaaaaa\"\n\
             [[video]]\nname = \"second\"\nurl = \"https://www.youtube.com/shorts/aaaaaaaaaaa\"\n",
        )
        .unwrap_err();
        assert!(matches!(error, CasebookError::DuplicateVideoId { .. }));
    }

    #[test]
    fn rejects_bad_names_and_urls() {
        let bad_name = VideosFile::try_from(
            "[[video]]\nname = \"Bad-Name\"\nurl = \"https://www.youtube.com/shorts/aaaaaaaaaaa\"\n",
        );
        assert!(bad_name.is_err());
        let error = VideosFile::try_from(
            "[[video]]\nname = \"no_id\"\nurl = \"https://www.youtube.com/@attackoncardboard/shorts\"\n",
        )
        .unwrap_err();
        assert!(matches!(error, CasebookError::InvalidVideoUrl { .. }));
    }
}
