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
/// The cost is an ability of the spell (`Modification::Cost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the
/// cost to be offered at all. Because it is an ability, the casting rules read it as layered
/// (613.1f), so a granted prowl (Hunting Velociraptor: “Dinosaur spells you cast have prowl
/// {2}{R}”) is offered like a printed one; the grant reaches a spell on the stack, so an
/// announced prowl cast of a dinosaur card from hand is not offered before the spell is on
/// the stack. “A player” is any player (no opponent restriction). “At the time it dealt that
/// damage” is answered from the snapshot recorded for that `DealDamage` event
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
/// An announced `CastForm::Alternative(702.76a/prowl, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that form
/// (601.3e), so an announced prowl cast whose condition is false is refused before the
/// card moves. A `CastForm::Normal` cast from hand is still put the “you may pay” question
/// in `r601_2c` as before, which differs from 601.2b’s announcement as the cast begins.
#[keyword("702.76a/prowl")]
pub fn prowl(mana: logic::Mana) -> logic::Keyword {
    YOU.may(pay(mana)).rather_than(MANA_COST).if_(prowl_condition())
}

/// "if its prowl cost was paid" (a card's own ability, e.g. Latchkey Faerie), read off this
/// spell's paid marker.
#[must_use]
pub fn was_prowled() -> logic::Condition {
    cost(ID).was_paid()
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

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::terms;

    use super::prowl;

    #[test]
    fn test_usage() {
        let keyword = prowl(cost![2, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.76a/prowl"));
        let alternative = keyword.alternative_cost().unwrap();
        assert_eq!(alternative.id, terms::KeywordId("702.76a/prowl"));
        assert_eq!(alternative.pay.mana, cost![2, U]);
        assert!(alternative.condition.is_some());
        assert_eq!(alternative.from, Some(terms::ZoneName::Hand));
        assert_eq!(alternative.pay.parts, Vec::<terms::CostPart>::new());
        assert!(!alternative.to_graveyard_if_not_cast);
        assert_eq!(
            keywords::prowl(cost![2, U]).alternative_cost().unwrap().pay.mana,
            cost![2, U]
        );
    }
}
