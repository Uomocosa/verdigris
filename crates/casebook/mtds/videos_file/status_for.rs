use std::path::Path;

use crate::CasebookError;
use crate::VideosFile;
use crate::listing;
use crate::videos;

pub fn status_for(
    videos: &VideosFile,
    short: &listing::ChannelShort,
    tests_dir: &Path,
) -> Result<listing::Status, CasebookError> {
    let id = videos::VideoId::try_from(short.url.as_str())?;
    let Some(entry) = videos.videos.iter().find(|entry| {
        videos::VideoId::try_from(entry.url.as_str()).is_ok_and(|entry_id| entry_id == id)
    }) else {
        return Ok(listing::Status::New);
    };
    if entry.is_discarded {
        return Ok(listing::Status::Discarded {
            reason: entry.reason.clone(),
        });
    }
    let test_file = tests_dir.join(format!("{}.rs", entry.name.as_str()));
    if test_file.is_file() {
        Ok(listing::Status::Implemented)
    } else {
        Ok(listing::Status::Listed)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::status_for;
    use crate::VideosFile;
    use crate::listing;

    const SHORT: &str = r#"{"id": "wCQObQeRedQ", "url": "https://www.youtube.com/shorts/wCQObQeRedQ", "title": "A $40 reason to #buysingles"}"#;

    #[test]
    fn test_usage() {
        let videos = VideosFile::try_from("max_comments = 50\n").unwrap();
        let short = listing::ChannelShort::try_from(SHORT).unwrap();
        let status = status_for(&videos, &short, tempdir().unwrap().path()).unwrap();
        assert_eq!(status, listing::Status::New);
    }

    #[test]
    fn listed_short_without_a_test_file() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"lightning_bolt\"\nurl = \"https://youtu.be/wCQObQeRedQ\"\n",
        )
        .unwrap();
        let short = listing::ChannelShort::try_from(SHORT).unwrap();
        let status = status_for(&videos, &short, tempdir().unwrap().path()).unwrap();
        assert_eq!(status, listing::Status::Listed);
    }

    #[test]
    fn listed_short_with_a_test_file() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"lightning_bolt\"\nurl = \"https://youtu.be/wCQObQeRedQ\"\n",
        )
        .unwrap();
        let short = listing::ChannelShort::try_from(SHORT).unwrap();
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("lightning_bolt.rs"), "").unwrap();
        let status = status_for(&videos, &short, dir.path()).unwrap();
        assert_eq!(status, listing::Status::Implemented);
    }

    #[test]
    fn discarded_short_shows_its_reason() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"discarded\"\nurl = \"https://youtu.be/wCQObQeRedQ\"\n\
             discarded = true\nreason = \"not an MTG case\"\n",
        )
        .unwrap();
        let short = listing::ChannelShort::try_from(SHORT).unwrap();
        let status = status_for(&videos, &short, tempdir().unwrap().path()).unwrap();
        assert_eq!(
            status,
            listing::Status::Discarded {
                reason: Some(String::from("not an MTG case"))
            }
        );
    }
}
