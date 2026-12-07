use std::process::Command;

use crate::CasebookError;
use crate::listing;

pub fn list(handle: &str, limit: usize) -> Result<Vec<listing::ChannelShort>, CasebookError> {
    let output = Command::new("yt-dlp")
        .args(["--flat-playlist", "--dump-json", "--playlist-end"])
        .arg(limit.to_string())
        .arg(listing::YtDlp::channel_url(handle))
        .output()?;
    if !output.status.success() {
        return Err(CasebookError::YtDlpFailed {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    String::from_utf8_lossy(&output.stdout).lines().map(listing::ChannelShort::try_from).collect()
}

// no test_usage necessary
