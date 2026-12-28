use crate::events;
use crate::prelude::*;

/// 702.48a
///
/// Offering is a static ability that functions while the spell with offering is on the stack.
/// “[Quality] offering” means “As an additional cost to cast this spell, you may sacrifice a
/// [quality] permanent. If you chose to pay the additional cost, this spell’s total cost is
/// reduced by the sacrificed permanent’s mana cost, and you may cast this spell any time you
/// could cast an instant.”
///
/// # See also
///
/// 702.48b You choose which permanent to sacrifice as you make choices for the spell (see rule
/// 601.2b), and you sacrifice that permanent as you pay the total cost (see rule 601.2h).
///
/// 702.48c Generic mana in the sacrificed permanent’s mana cost reduces generic mana in the
/// spell’s total cost. Colored and colorless mana in the sacrificed permanent’s mana cost reduces
/// mana of the same type in spell’s total cost, and any excess reduces that much generic mana in
/// spell’s total cost. (See rule 118.7.)
///
/// # Notes
///
/// The cost is an ability of the spell (`additional_cost(ID).may(sacrifice(one(..)))`, one
/// `CostPart::Sacrifice` part, chosen at 601.2e and paid at 601.2h as a `Sacrifice` attempt
/// (701.21a). The reduction is written in this keyword
/// (`THIS.costs_less(paid_with(ID).mana_cost())`): when the sacrifice answer is taken
/// (`r601_2h_pay`) the engine reads it back, resolves `paid_with(ID)` to the sacrificed
/// permanent and reduces the spell's total cost by that permanent's mana cost (702.48c,
/// rule 118.7's `reduced_by` shape), for whichever offering instance was paid.
///
/// The instant-speed permission is flash's waiver (702.8a) on the sorcery-timing restriction:
/// the engine checks that restriction at 601.2a, before the 601.2b announcement that chooses
/// the offering cost, so the waiver is granted there unconditionally and the choice is
/// enforced when the announcement is taken (`r601_2c_targets`): declining offering at a moment
/// sorcery timing forbids (no sorcery window, no other timing waiver) returns the cast
/// (`CannotCast`), as 702.48a allows it only “[i]f you chose to pay the additional cost”.
#[keyword("702.48a/offering")]
pub fn offering(quality: logic::Filter) -> logic::Keyword {
    additional_cost(ID).may(sacrifice(one(quality)));
    THIS.costs_less(paid_with(ID).mana_cost());
    THIS.ignores(events::cast::SORCERY_TIMING).if_(&casting())
}
