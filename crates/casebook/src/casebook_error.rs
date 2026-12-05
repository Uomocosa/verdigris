#[derive(Debug, thiserror::Error)]
pub enum CasebookError {
    #[error("cannot perform I/O")]
    Io {
        #[from]
        source: std::io::Error,
    },
    #[error("cannot parse videos.toml")]
    VideosToml {
        #[from]
        source: toml::de::Error,
    },
    #[error("cannot parse a channel listing line")]
    ListingJson {
        #[from]
        source: serde_json::Error,
    },
    #[error("duplicate video name `{name}`")]
    DuplicateVideoName { name: String },
    #[error("duplicate video id `{id}`")]
    DuplicateVideoId { id: String },
    #[error("invalid video name `{name}`")]
    InvalidVideoName { name: String },
    #[error("invalid video URL `{url}`")]
    InvalidVideoUrl { url: String },
    #[error("yt-dlp failed with {status}: {stderr}")]
    YtDlpFailed {
        status: std::process::ExitStatus,
        stderr: String,
    },
}
