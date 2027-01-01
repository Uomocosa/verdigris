use crate::prelude::*;

/// 506.5. A creature attacks alone if it’s the only creature declared as an attacker during the
/// declare attackers step.
///
/// # Restates
///
/// 702.83b A creature “attacks alone” if it’s the only creature declared as an attacker in a given
/// combat phase. See rule 506.5.
#[definition("506.5/attack-alone")]
pub fn attack_alone() -> Definition<events::Attack> {
    ATTACK & count(attacking() & creature()).is(exactly(1))
}
