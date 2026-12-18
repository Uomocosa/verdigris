use crate::actions;
use crate::rules;

pub struct PendingEntering<E> {
    pub choice: actions::Choice,
    pub event: E,
    pub applied: Vec<rules::ReplacementInstance>,
    pub instance: rules::ReplacementInstance,
    pub modification: vocabulary::terms::EnteringModification,
}
