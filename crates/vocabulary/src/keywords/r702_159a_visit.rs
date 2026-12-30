use crate::definitions;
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
/// The lit-up numbers belong to the card, not to this keyword (717.1: “multiple Attraction
/// cards with the same English name may have different numbers lit up”): the card writes
/// them with `.lit_up([2, 6])`, and this ability's intervening-if asks whether the result is
/// lit up on this Attraction. “Claim the prize” (702.159b) is part of the visit ability's own
/// effect text on the card, not a second ability here; no fixture claims a prize yet.
#[keyword("702.159/visit")]
pub fn visit(effect: logic::Effect) -> logic::Keyword {
    whenever(
        THIS.provided(definitions::VISIT).if_(result().is_lit_up_on(THIS)),
        |_| effect,
    )
}
