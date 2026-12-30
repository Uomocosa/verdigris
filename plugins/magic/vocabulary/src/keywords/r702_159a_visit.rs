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
        THIS.provided(ROLL_TO_VISIT).if_(result().is_lit_up_on(THIS)),
        |_| effect,
    )
}

/// “Roll to visit” (702.159a), performed by 701.52a.
///
/// # Notes
///
/// Being visited (701.52a) needs the Attraction's controller to be the rolling player; the
/// lit-up numbers belong to the card (717.1), and each visit ability's intervening-if
/// (702.159a) asks whether the result is lit up on this Attraction, so `ROLL_TO_VISIT` alone does
/// not say which numbers light it.
pub const ROLL_TO_VISIT: logic::Definition<events::RollToVisit> =
    logic::Definition::new(ROLL_TO_VISIT_ID, default);

/// The result rolled to visit Attractions (701.52a): “if the result is equal to a number
/// that is lit up” (702.159a).
#[must_use]
pub const fn result() -> terms::ArgId {
    events::RollToVisit::RESULT
}

const ROLL_TO_VISIT_ID: terms::DefinitionId = terms::DefinitionId("702.159a/roll-to-visit");

fn default() -> logic::Definition {
    (logic::Definition::<events::RollToVisit>::event_by::<events::RollToVisit>(
        events::RollToVisit::ATTRACTION,
    ) & events::RollToVisit::ATTRACTION.controlled_by(events::RollToVisit::PLAYER))
    .into()
}
