use crate::prelude::*;

/// 702.74a
///
/// Evoke represents two abilities: a static ability that functions in any zone from which the card
/// with evoke can be cast and a triggered ability that functions on the battlefield. “Evoke
/// [cost]” means “You may cast this card by paying [cost] rather than paying its mana cost” and
/// “When this permanent enters, if its evoke cost was paid, its controller sacrifices it.” Casting
/// a spell for its evoke cost follows the rules for paying alternative costs in rules 601.2b and
/// 601.2f–h.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost. Because it is an ability, the casting
/// rules read it as layered (613.1f), so a granted evoke is offered like a printed one.
/// “You may pay” is the caster's yes/no pick
/// while casting, asked by `r601_2c_targets`. The battlefield ability is an intervening-if
/// (603.4) on the paid marker, read back from `CastWithAlternativeCost` via
/// `PaidAlternativeCost` (the squad shape, 702.157a).
///
/// An announced `CastForm::Alternative(702.74a/evoke, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[keyword("702.74a/evoke")]
pub fn evoke(cost: logic::Mana) -> logic::Keyword {
    YOU.may(pay(cost)).rather_than(MANA_COST);
    when(
        THIS.provided(ENTER).if_(card_text::cost(ID).was_paid()),
        |_| sacrifice(THIS),
    )
}
