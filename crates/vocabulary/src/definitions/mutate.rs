use crate::prelude::*;

/// 702.140d
///
/// An ability that triggers whenever a creature mutates triggers when a spell merges with a
/// creature as a result of a resolving mutating creature spell.
pub const MUTATE: logic::Definition<events::Merge> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("702.140d/mutate");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::Merge>()
}
