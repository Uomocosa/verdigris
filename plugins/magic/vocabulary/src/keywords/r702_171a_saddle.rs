use crate::prelude::*;

/// 702.171a Saddle is an activated ability.
///
/// “Saddle N” means “Tap any number of other untapped creatures you control with total power N
/// or greater: This permanent becomes saddled until end of turn. Activate only as a sorcery.”
///
/// # Notes
///
/// 702.171c A creature “saddles” a permanent as it’s tapped to pay the cost to activate a
/// permanent’s saddle ability. The tapped set is left on the stack object as `TapOthersChosen`
/// for a future “saddles” trigger; no card needs it yet.
#[keyword("702.171/saddle")]
pub fn saddle(amount: i32) -> logic::Keyword {
    activated(
        tap(any_number_of(another(creature()) & controlled_by(YOU))
            .with_total_power(at_least(amount))),
        THIS.becomes(SADDLED),
    )
    .only_as_a_sorcery()
}
