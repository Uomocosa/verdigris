use crate::events;
use crate::prelude::*;

/// 702.137a
///
/// Spectacle is a static ability that functions on the stack. “Spectacle [cost]” means “You may
/// pay [cost] rather than pay this spell’s mana cost if an opponent lost life this turn.”
/// Casting a spell for its spectacle cost follows the rules for paying alternative costs in
/// rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::CastingCost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the
/// cost to be offered at all. Because it is an ability, the casting rules read it as layered
/// (613.1f), so a granted spectacle is offered like a printed one. The condition composes the
/// named `LOSE_LIFE` definition: an opponent
/// of the caster (`AnyPlayer` over `OPPONENT`, asked of the casting event) who is the player
/// of a `LoseLife` event in this turn's history (`happened(...).this_turn()`).
/// “You may pay” is the caster's yes/no pick while casting, asked by `r601_2c_targets`.
///
/// An announced `CastForm::Alternative(702.137a/spectacle, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[keyword("702.137a/spectacle")]
pub fn spectacle(mana: logic::Cost) -> logic::Keyword {
    YOU.may(pay(mana)).rather_than(MANA_COST).if_(opponent_lost_life_this_turn())
}

/// "an opponent lost life this turn" (702.137a), resolved against the caster: `OPPONENT`
/// is asked of the casting event (`AnyPlayer`), and each candidate opponent must be the
/// player of a `LoseLife` event in this turn's history (`.at(PLAYER)`).
fn opponent_lost_life_this_turn() -> logic::Condition {
    happened(LOSE_LIFE).at(events::LoseLife::PLAYER).this_turn().of(OPPONENT)
}
