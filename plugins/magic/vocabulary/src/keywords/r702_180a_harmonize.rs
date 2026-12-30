use crate::prelude::*;

/// 702.180a
///
/// Harmonize represents three static abilities: one that functions while the card is in a player’s
/// graveyard and two that function while the spell with harmonize is on the stack. “Harmonize
/// [cost]” means “You may cast this card from your graveyard by paying [cost] and tapping up to
/// one untapped creature you control rather than paying this spell’s mana cost,” “If you cast this
/// spell using its harmonize ability, its total cost is reduced by an amount of generic mana equal
/// to the tapped creature’s power,” and “If the harmonize cost was paid, exile this card instead of
/// putting it anywhere else any time it would leave the stack.” Casting a spell using its harmonize
/// ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.180b You choose which creature to tap as you choose to pay a spell’s harmonize cost (see
/// rule 601.2b), and then tap that creature as you pay the total cost.
///
/// # Notes
///
/// The cost is written on the permission (the escape shape, 702.138a):
/// `THIS.may_be_cast_from(GRAVEYARD).by((pay(cost) & tap(up_to(1, creature())))
/// .rather_than(MANA_COST))`:
/// the creature is chosen and tapped at 601.2e,
/// before the 601.2g mana window. The reduction is written in this keyword
/// (`THIS.costs_less(paid_with(ID).power())`): when the cost answer is taken at 601.2h the
/// engine reads it back, resolves `paid_with(ID)` to the tapped creature and lowers the
/// spell's generic mana by its current power. The third static ability is the
/// stack replacement written out in the keyword body (the flashback shape, 702.34a): if the
/// harmonize cost was paid, the spell is exiled instead of being put anywhere else when it
/// would leave the stack. A spell already going to exile is not replaced: exiling it instead
/// of exiling it is not a replacement, and the replacement enumeration in the engine skips it.
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.180a/harmonize, 0)` is recorded on the
/// spell and taken exactly in `r601_2c`, never re-asked (601.2b).
#[keyword("702.180a/harmonize")]
pub fn harmonize(cost: logic::Mana) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD)
        .by((pay(cost) & tap(up_to(1, creature() & controlled_by(YOU)))).rather_than(MANA_COST));
    THIS.costs_less(paid_with(ID).power());
    if_(THIS).would(leave(STACK)).if_(cost_of(ID).was_paid()).instead(exile(THIS))
}
