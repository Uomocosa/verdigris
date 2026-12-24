use crate::prelude::*;

/// 702.76a
///
/// Prowl is a static ability that functions on the stack. “Prowl [cost]” means “You may pay
/// [cost] rather than pay this spell’s mana cost if a player was dealt combat damage this turn
/// by a source that, at the time it dealt that damage, was under your control and had any of
/// this spell’s creature types.” Casting a spell for its prowl cost follows the rules for
/// paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the cost
/// to be offered at all. “A player” is any player (no opponent restriction). “At the time it
/// dealt that damage” is answered from the snapshot recorded for that `DealDamage` event
/// (controller, card types and creature types, taken after state-based actions from last known
/// information), not from the source's current characteristics; see 608.2i. The snapshot is
/// taken in Cleanup, after state-based actions, so a change between the damage being dealt
/// and Cleanup — in particular a type or control change made by a resolving combat-damage
/// trigger while the source is still alive — can be misread against the words “at the time it
/// dealt that damage”. Two further limits: the datalog solver answers the source's conditions
/// from current facts, not from the recorded snapshot, so a control or type change between the
/// damage and the cast would make solver and engine differ against “at the time it dealt that
/// damage” until the solver joins the snapshot rows; and the engine reads the default meaning
/// of “combat damage” in history, so a card that widens that definition is not seen against
/// “a player was dealt combat damage this turn”.
///
/// An announced `CastForm::Alternative(702.76a/prowl)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that form
/// (601.3e), so an announced prowl cast whose condition is false is refused before the
/// card moves. A `CastForm::Normal` cast from hand is still put the “you may pay” question
/// in `r601_2c` as before, which differs from 601.2b’s announcement as the cast begins.
#[must_use]
pub fn prowl(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: Vec::new(),
            condition: Some(prowl_condition()),
            from: terms::ZoneName::Hand,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.76a/prowl");

/// "if its prowl cost was paid" (a card's own ability, e.g. Latchkey Faerie), read off this
/// spell's paid marker.
#[must_use]
pub fn was_prowled() -> logic::Condition {
    logic::Condition::PaidAlternativeCost(ID).of(THIS)
}

/// 702.76a: a player was dealt combat damage this turn by a source that, at the time it dealt
/// that damage, was under your control and had any of this spell's creature types.
fn prowl_condition() -> logic::Condition {
    happened(
        (any_source() & controlled_by(YOU) & sharing_a(CREATURE_TYPE).with(THIS))
            .provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
    )
    .this_turn()
}

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}
