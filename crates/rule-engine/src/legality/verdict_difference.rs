use frogmyr::Rel;
use frogmyr::Value;
use thiserror::Error;

use crate::legality;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VerdictDifference {
    #[error("expected but not actual: {expected_only:?}; actual but not expected: {actual_only:?}")]
    Differs {
        expected_only: Vec<(Rel, Vec<Value>)>,
        actual_only: Vec<(Rel, Vec<Value>)>,
    },
    #[error("the event has no card and holder arguments to compare")]
    NoEventArguments,
    #[error(transparent)]
    Translation(#[from] legality::TranslationError),
    #[error(transparent)]
    Evaluation(#[from] frogmyr::EngineError),
}
