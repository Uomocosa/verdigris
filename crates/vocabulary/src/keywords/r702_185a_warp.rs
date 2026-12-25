use crate::events;
use crate::prelude::*;

/// 702.185a
///
/// Warp represents two static abilities that function while the card with warp is on the stack,
/// one of which may create a delayed triggered ability. “Warp [cost]” means “You may cast this
/// card from your hand by paying [cost] rather than its mana cost” and “If this spell’s warp cost
/// was paid, exile the permanent this spell becomes at the beginning of the next end step. Its
/// owner may cast this card after the current turn has ended for as long as it remains exiled.”
/// Casting a spell for its warp cost follows the rules for paying alternative costs in rules
/// 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.185b Some effects refer to “warped” cards in exile. A warped card in exile is one that was
/// exiled by the delayed triggered ability created by a warp ability.
///
/// 702.185c Some effects refer to whether “a spell was warped this turn.” This means that a spell
/// was cast for its warp cost this turn.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::CastingCost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost, and “You may cast” is the caster's
/// yes/no pick while casting, asked by `r601_2c_targets`. The delayed exile is the dash shape
/// (702.109a): an intervening-if (603.4) triggered ability on entering, read back from
/// `CastWithAlternativeCost` via `PaidAlternativeCost`, creates
/// `delayed(at(the_next(END_STEP), ..))` exiling this permanent. Casting it again from exile
/// is the graveyard-shape permission
/// (`THIS.may_be_cast_from(terms::OwnedZoneName::new(terms::ZoneName::Exile)).if_(..)`, the escape
/// shape, 702.138a), at its mana cost.
///
/// The delayed exile marks the new object it becomes in exile as [`WARPED`] (702.185b), set by
/// the move's follow-up on the new entity (400.7j), and the cast-from-exile waiver requires that
/// designation and that the card was not exiled this turn, so it may be cast only after the
/// current turn has ended, for as long as it remains exiled (702.185a).
///
/// Deviation: 702.185c's “a spell was warped this turn” is not tracked. The delayed triggered
/// ability is created by an intervening-if triggered ability on entering resolving, where
/// 702.185a makes it a static ability on the stack (603.7g), as in dash and blitz: countering
/// the entering trigger prevents the delayed trigger from ever being created.
///
/// An announced `CastForm::Alternative(702.185a/warp, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[keyword("702.185a/warp")]
pub fn warp(mana: logic::Cost) -> logic::Keyword {
    THIS.may_be_cast_from(terms::OwnedZoneName::new(terms::ZoneName::Exile)).if_(warped_castable());
    YOU.may(pay(mana)).rather_than(MANA_COST);
    when(THIS.provided(ENTER).if_(cost(ID).was_paid()), |_| {
        delayed(at(the_next(END_STEP), |_| {
            exile(THIS).then(|created| becomes(WARPED).object_from(created))
        }))
    })
}

/// 702.185b: a warped card in exile is one that was exiled by the delayed triggered ability
/// created by a warp ability.
pub const WARPED: terms::Designation = terms::Designation("702.185b/warped");

/// 702.185a: “may cast this card after the current turn has ended for as long as it remains
/// exiled”, resolved against the cast.
fn warped_castable() -> logic::Condition {
    logic::Condition::HasDesignation(WARPED).of(events::Cast::SPELL) & !exiled_this_turn()
}

fn exiled_this_turn() -> logic::Condition {
    happened(MOVE_TO_ZONE & zone_is(EXILE).of(events::MoveToZone::TO))
        .at(events::MoveToZone::OBJECT)
        .this_turn()
        .of(events::Cast::SPELL)
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::warp;

    #[test]
    fn test_usage() {
        let keyword = warp(cost![3]);
        assert_eq!(keyword.id, terms::KeywordId("702.185a/warp"));
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost::mana_only(
                terms::KeywordId("702.185a/warp"),
                cost![3],
                terms::ZoneName::Hand,
            ))
        );
        assert_eq!(keyword.abilities().len(), 3);
    }
}
