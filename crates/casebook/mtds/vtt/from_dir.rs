use std::path::Path;

use crate::CasebookError;
use crate::fetch;

pub fn from_dir(dir: &Path) -> Result<Option<fetch::Vtt>, CasebookError> {
    let mut best: Option<(u8, String)> = None;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let Some(language) =
            file_name.strip_prefix("meta.").and_then(|name| name.strip_suffix(".vtt"))
        else {
            continue;
        };
        let score = match language {
            "en" => 4,
            "en-orig" => 3,
            other if other.starts_with("en-") => 2,
            _ => 1,
        };
        if best.as_ref().is_none_or(|(best_score, best_name)| {
            score > *best_score || (score == *best_score && file_name < *best_name)
        }) {
            best = Some((score, file_name));
        }
    }
    let Some((_, file_name)) = best else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(dir.join(file_name))?;
    Ok(Some(fetch::Vtt::from(text)))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::from_dir;

    #[test]
    fn test_usage() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("meta.en.vtt"),
            "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\n<c>manual</c>\n",
        )
        .unwrap();
        let vtt = from_dir(dir.path()).unwrap().unwrap();
        assert_eq!(vtt.to_text(), "manual\n");
    }

    #[test]
    fn prefers_manual_en_over_auto_languages() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("meta.en-orig.vtt"), "WEBVTT\nauto\n").unwrap();
        fs::write(dir.path().join("meta.en.vtt"), "WEBVTT\nmanual\n").unwrap();
        let vtt = from_dir(dir.path()).unwrap().unwrap();
        assert_eq!(vtt.to_text(), "manual\n");
    }

    #[test]
    fn returns_none_without_subtitle_files() {
        let dir = tempdir().unwrap();
        assert!(from_dir(dir.path()).unwrap().is_none());
    }
}
