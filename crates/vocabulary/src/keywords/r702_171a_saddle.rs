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
#[must_use]
pub fn saddle(amount: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(amount), |amount| {
        abilities(terms::TotalPower(u32::try_from(**amount).unwrap_or(0)))
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.171/saddle");

fn abilities(total: terms::TotalPower) -> Vec<terms::Modification> {
    modifications![
        activated(
            logic::Cost::default() & terms::TapOthers::TotalPower(total),
            THIS.becomes(SADDLED),
        )
        .only_as_a_sorcery()
    ]
}
