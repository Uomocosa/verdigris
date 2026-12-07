use std::path::Path;
use std::process::Command;

use crate::CasebookError;

pub fn fetch(dir: &Path, url: &str, max_comments: usize) -> Result<(), CasebookError> {
    let output = Command::new("yt-dlp")
        .args([
            "--skip-download",
            "--write-info-json",
            "--write-subs",
            "--write-auto-subs",
            "--sub-langs",
            "en.*",
            "--sub-format",
            "vtt",
            "--write-comments",
            "--extractor-args",
        ])
        .arg(format!(
            "youtube:max_comments={max_comments},all,0,0;comment_sort=top"
        ))
        .arg("-o")
        .arg(dir.join("meta"))
        .arg(url)
        .output()?;
    if !output.status.success() {
        return Err(CasebookError::YtDlpFailed {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(())
}

// no test_usage necessary
