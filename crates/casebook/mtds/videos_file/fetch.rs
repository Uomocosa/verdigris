use std::path::Path;

use crate::CasebookError;
use crate::VideosFile;
use crate::fetch;
use crate::videos;

pub fn fetch(
    videos: &VideosFile,
    name: Option<&videos::VideoName>,
    force: bool,
    downloads_dir: &Path,
) -> Result<Vec<fetch::Outcome>, CasebookError> {
    let entries: Vec<&videos::VideoEntry> = match name {
        Some(name) => {
            let entry = videos
                .videos
                .iter()
                .find(|entry| entry.name.as_str() == name.as_str())
                .ok_or_else(|| CasebookError::UnknownVideo {
                    name: name.to_string(),
                })?;
            if entry.is_discarded {
                return Err(CasebookError::DiscardedVideo {
                    name: name.to_string(),
                });
            }
            if !force && downloads_dir.join(entry.name.as_str()).join("meta.json").is_file() {
                return Ok(vec![fetch::Outcome::Skipped {
                    name: entry.name.clone(),
                }]);
            }
            vec![entry]
        }
        None => videos
            .videos
            .iter()
            .filter(|entry| !entry.is_discarded)
            .filter(|entry| {
                force || !downloads_dir.join(entry.name.as_str()).join("meta.json").is_file()
            })
            .collect(),
    };
    Ok(entries
        .into_iter()
        .map(|entry| {
            let name = entry.name.clone();
            match fetch::Download::run(entry, downloads_dir, videos.max_comments) {
                Ok(outcome) => outcome,
                Err(source) => fetch::Outcome::Failed { name, source },
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::fetch;
    use crate::VideosFile;
    use crate::fetch::Outcome;
    use crate::videos;

    #[test]
    fn test_usage() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"discarded\"\nurl = \"https://youtu.be/aaaaaaaaaaa\"\ndiscarded = true\n",
        )
        .unwrap();
        let outcomes = fetch(&videos, None, false, tempdir().unwrap().path()).unwrap();
        assert!(outcomes.is_empty());
    }

    #[test]
    fn ignores_videos_that_have_meta_json() {
        let dir = tempdir().unwrap();
        let downloads = dir.path().join("downloads");
        fs::create_dir_all(downloads.join("already")).unwrap();
        fs::write(downloads.join("already/meta.json"), "{}").unwrap();
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"already\"\nurl = \"https://youtu.be/aaaaaaaaaaa\"\n",
        )
        .unwrap();
        let outcomes = fetch(&videos, None, false, &downloads).unwrap();
        assert!(outcomes.is_empty());
        let already = videos::VideoName::try_from(String::from("already")).unwrap();
        let named = fetch(&videos, Some(&already), false, &downloads).unwrap();
        assert_eq!(named.len(), 1);
        assert!(matches!(&named[0], Outcome::Skipped { .. }));
    }

    #[test]
    fn rejects_unknown_and_discarded_names() {
        let videos = VideosFile::try_from(
            "[[video]]\nname = \"discarded\"\nurl = \"https://youtu.be/aaaaaaaaaaa\"\ndiscarded = true\n",
        )
        .unwrap();
        let dir = tempdir().unwrap();
        let missing = videos::VideoName::try_from(String::from("missing")).unwrap();
        assert!(fetch(&videos, Some(&missing), false, dir.path()).is_err());
        let discarded = videos::VideoName::try_from(String::from("discarded")).unwrap();
        assert!(fetch(&videos, Some(&discarded), false, dir.path()).is_err());
    }
}
