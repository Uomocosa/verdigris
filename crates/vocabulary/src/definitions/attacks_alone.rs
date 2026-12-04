use crate::prelude::*;

/// 506.5. A creature attacks alone if it’s the only creature declared as an attacker during the
/// declare attackers step.
///
/// # Restates
///
/// 702.83b A creature “attacks alone” if it’s the only creature declared as an attacker in a given
/// combat phase. See rule 506.5.
pub const ATTACKS_ALONE: logic::Definition<events::Attack> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("506.5/attacks-alone");

fn default() -> logic::Definition {
    (ATTACKS & count(attacking() & creature()).is(exactly(1))).into()
}
