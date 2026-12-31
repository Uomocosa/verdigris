use thiserror::Error;

#[derive(Debug, Error)]
pub enum ImageFetchError {
    #[cfg(not(target_family = "wasm"))]
    #[error("image request failed")]
    Request {
        #[source]
        source: reqwest::Error,
    },
    #[error("image metadata was not valid JSON")]
    Json {
        #[source]
        source: serde_json::Error,
    },
    #[error("Scryfall returned status {status}")]
    Status {
        status: u16,
        retry_after_secs: Option<u64>,
    },
    #[error("no image URIs for {name}")]
    MissingImages { name: String },
    #[error("card image source is unavailable")]
    Unavailable,
}
