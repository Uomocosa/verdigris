#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    #[error("unknown rule: {0}")]
    UnknownRule(String),
}
