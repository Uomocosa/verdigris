use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    #[error("unknown rule: {0}")]
    UnknownRule(String),
    #[error("rule {0} cannot be replaced with an SDK function in this trial")]
    NotReplaceable(String),
    #[error("unknown event: {0:?}")]
    UnknownEvent(terms::EventId),
}
