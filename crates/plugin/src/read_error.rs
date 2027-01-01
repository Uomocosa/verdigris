#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReadError {
    #[error("the game cannot answer this filter: {0}")]
    UnsupportedFilter(String),
    #[error("reading the game failed: {0}")]
    Failed(String),
}
