#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExpectError {
    #[error("expectation failed:\n{0}")]
    Differences(String),
}
