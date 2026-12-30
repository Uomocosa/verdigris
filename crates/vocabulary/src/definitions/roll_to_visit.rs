use crate::prelude::*;

/// 702.159a
///
/// Visit is a keyword ability found on Attraction cards (see rule 717). “Visit —
/// [Effect]” means “Whenever you roll to visit your Attractions, if the result is equal to a
/// number that is lit up on this Attraction, [effect].” See rule 701.52, “Roll to Visit Your
/// Attractions.”
///
/// # Notes
///
/// Being visited (701.52a) needs the Attraction's controller to be the rolling player; the
/// lit-up numbers belong to the card (717.1), and each visit ability's intervening-if
/// (702.159a) asks whether the result is lit up on this Attraction, so `ROLL_TO_VISIT` alone does
/// not say which numbers light it.
pub const ROLL_TO_VISIT: logic::Definition<events::RollToVisit> =
    logic::Definition::new(ID, default);

/// The result rolled to visit Attractions (701.52a): “if the result is equal to a number
/// that is lit up” (702.159a).
#[must_use]
pub const fn result() -> terms::ArgId {
    events::RollToVisit::RESULT
}

const ID: terms::DefinitionId = terms::DefinitionId("702.159a/roll-to-visit");

fn default() -> logic::Definition {
    (logic::Definition::<events::RollToVisit>::event_by::<events::RollToVisit>(
        events::RollToVisit::ATTRACTION,
    ) & events::RollToVisit::ATTRACTION.controlled_by(events::RollToVisit::PLAYER))
    .into()
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic::event::Event;
    use crate::terms;

    use super::ROLL_TO_VISIT;

    #[test]
    fn test_usage() {
        assert_eq!(
            ROLL_TO_VISIT.events(),
            [(
                events::RollToVisit::ID,
                terms::ArgRef::Arg(events::RollToVisit::ATTRACTION)
            )]
        );
    }
}
