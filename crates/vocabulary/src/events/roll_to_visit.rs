use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 701.52a
///
/// To roll to visit your Attractions, roll a six-sided die. Then if you control one or
/// more Attractions with a number lit up that is equal to that result, each of those
/// Attractions has been “visited” and its visit ability triggers.
///
/// One event is announced per Attraction the rolling player controls, each carrying the same
/// rolled `result`: the Attraction is the event's subject, so a visit ability on it reads
/// `THIS.provided(ROLL_TO_VISIT)` (702.159a) exactly as other `provided` triggers read theirs. The
/// roll itself is one die roll (seeded `GameRng`, made by the announcing rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RollToVisit {
    #[arg]
    pub attraction: Entity,
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub result: u32,
}

impl Event for RollToVisit {
    const ID: terms::EventId = terms::EventId("701.52/roll-to-visit");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTRACTION);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::RollToVisit;

    #[test]
    fn roll_to_visit_args_are_bound() {
        let attraction = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = RollToVisit {
            attraction,
            player,
            result: 4,
        };
        assert_eq!(
            event.arg(RollToVisit::ATTRACTION),
            Some(crate::logic::ArgValue::Entity(attraction))
        );
        assert_eq!(
            event.arg(RollToVisit::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(RollToVisit::RESULT),
            Some(crate::logic::ArgValue::Amount(4))
        );
        assert_eq!(RollToVisit::ID, terms::EventId("701.52/roll-to-visit"));
        assert_eq!(
            RollToVisit::HOLDER,
            terms::ArgRef::Arg(RollToVisit::ATTRACTION)
        );
        assert_eq!(
            RollToVisit::args(),
            &[
                RollToVisit::ATTRACTION,
                RollToVisit::PLAYER,
                RollToVisit::RESULT
            ]
        );
    }
}
