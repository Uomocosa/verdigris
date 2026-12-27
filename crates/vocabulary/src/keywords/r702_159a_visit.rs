use crate::prelude::*;

/// 702.159a
///
/// Visit is a keyword ability found on Attraction cards (see rule 717). “Visit —
/// [Effect]” means “Whenever you roll to visit your Attractions, if the result is equal to a
/// number that is lit up on this Attraction, [effect].” See rule 701.52, “Roll to Visit Your
/// Attractions.”
///
/// # See also
///
/// 702.159b Some Attractions instruct a player to “claim the prize,” followed by a second
/// paragraph that starts with the word “Prize” and a long dash. This text is part of its
/// visit ability. To claim the prize of an Attraction, perform the actions listed after the
/// long dash.
///
/// # Notes
///
/// The lit-up numbers are printed per Attraction printing (717.1: “multiple Attraction cards
/// with the same English name may have different numbers lit up”), so the card passes its own
/// printing's numbers: `visit(vec![2, 6], draw(1))` is Information Booth 218a. “Claim the prize”
/// (702.159b) is part of the visit ability's own effect text on the card, not a second
/// ability here; no fixture claims a prize yet.
#[keyword("702.159/visit")]
pub fn visit(lit_numbers: Vec<u32>, effect: logic::Effect) -> logic::Keyword {
    let result_is =
        |number: &u32| result().is_amount(exactly(i32::try_from(*number).unwrap_or(i32::MAX)));
    let lit_up = lit_numbers.first().map_or_else(never, |first| {
        lit_numbers.iter().skip(1).fold(result_is(first), |lit_up, number| {
            lit_up | result_is(number)
        })
    });
    whenever(THIS.provided(VISIT).if_(lit_up), |_| effect)
}
