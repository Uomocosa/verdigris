use crate::ATTACKS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 506.5. A creature attacks alone if it’s the only creature declared as an attacker during the
/// declare attackers step.
///
/// # Restates
///
/// 702.83b A creature “attacks alone” if it’s the only creature declared as an attacker in a given
/// combat phase. See rule 506.5.
pub const ATTACKS_ALONE: logic::Definition = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("506.5/attacks-alone");

fn default() -> logic::Definition {
    ATTACKS
        & card_text::count(card_text::attacking() & card_text::creature()).is(card_text::exactly(1))
}
