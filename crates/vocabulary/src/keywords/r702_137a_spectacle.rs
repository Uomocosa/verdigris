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
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the cost
/// to be offered at all. The condition composes the named `LOSE_LIFE` definition: an opponent
/// of the caster (`AnyPlayer` over `OPPONENT`, asked of the casting event) who is the player
/// of a `LoseLife` event in this turn's history (`happened(...).this_turn()`).
/// “You may pay” is the caster's yes/no pick while casting, asked by `r601_2c_targets`.
#[must_use]
pub fn spectacle(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: Vec::new(),
            condition: Some(opponent_lost_life_this_turn()),
            from: terms::ZoneName::Hand,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.137a/spectacle");

/// "an opponent lost life this turn" (702.137a), resolved against the caster: `OPPONENT`
/// is asked of the casting event (`AnyPlayer`), and each candidate opponent must be the
/// player of a `LoseLife` event in this turn's history (`.at(PLAYER)`).
fn opponent_lost_life_this_turn() -> logic::Condition {
    happened(LOSE_LIFE).at(events::LoseLife::PLAYER).this_turn().of(OPPONENT)
}

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}
