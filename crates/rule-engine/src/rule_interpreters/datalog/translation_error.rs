use crate::rules;
use frogmyr::EngineError;
use frogmyr::Rel;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TranslationError {
    #[error("condition is not a translatable legality atom: {0:?}")]
    Untranslatable(rules::Condition),
    #[error("datalog engine failed")]
    Engine(#[from] EngineError),
    #[error("no fact projector produces the relation the program reads: {0:?}")]
    UnprojectedRelation(Rel),
}
