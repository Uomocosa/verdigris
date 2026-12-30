#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    #[error("unknown rule: {0}")]
    UnknownRule(String),
    #[error("cannot replace rule {id}: it is {actual}, not {expected}")]
    WrongKind {
        id: String,
        expected: &'static str,
        actual: &'static str,
    },
    #[error("rule {0} cannot be replaced with an SDK function in this trial")]
    NotReplaceable(String),
}
