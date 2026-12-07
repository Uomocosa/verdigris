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
    #[error("cannot process JSON")]
    Json {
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
    #[error("cannot write JSON")]
    WriteJson {
        #[source]
        source: serde_json::Error,
    },
    #[error("no such video `{name}` in videos.toml")]
    UnknownVideo { name: String },
    #[error("video `{name}` is discarded")]
    DiscardedVideo { name: String },
    #[error("{count} video(s) failed to fetch")]
    FetchFailures { count: usize },
}
