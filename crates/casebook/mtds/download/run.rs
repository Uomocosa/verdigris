use std::fs;
use std::path::Path;

use crate::CasebookError;
use crate::fetch;
use crate::listing;
use crate::videos;

pub fn run(
    entry: &videos::VideoEntry,
    downloads_dir: &Path,
    max_comments: usize,
) -> Result<fetch::Outcome, CasebookError> {
    let dir = downloads_dir.join(entry.name.as_str());
    fs::create_dir_all(&dir)?;
    listing::YtDlp::fetch(&dir, entry.url.as_str(), max_comments)?;
    let info_text = fs::read_to_string(dir.join("meta.info.json"))?;
    let info = fetch::InfoJson::try_from(info_text.as_str())?;
    let meta = info.to_meta(&entry.name, entry.url.as_str());
    let meta_json = serde_json::to_string_pretty(&meta)
        .map_err(|source| CasebookError::WriteJson { source })?;
    fs::write(dir.join("meta.json"), meta_json)?;
    let comments_json = serde_json::to_string_pretty(&info.comments)
        .map_err(|source| CasebookError::WriteJson { source })?;
    fs::write(dir.join("comments.json"), comments_json)?;
    let outcome = match fetch::Vtt::from_dir(&dir)? {
        Some(vtt) => {
            fs::write(dir.join("transcript.txt"), vtt.to_text())?;
            fetch::Outcome::Fetched {
                name: entry.name.clone(),
            }
        }
        None => fetch::Outcome::NoTranscript {
            name: entry.name.clone(),
        },
    };
    Ok(outcome)
}

// no test_usage necessary
