use verdigris_event_derive::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 730.1.
///
/// Day and night are designations that the game itself can have. The game starts with
/// neither designation. “It becomes day” and “it becomes night” refer to the game gaining the
/// day or night designation. It can become day or night through the daybound and nightbound
/// keyword abilities (see rule 702.145). Other effects can also make it day or night. Once it
/// has become day or night, the game will have exactly one of those designations from that
/// point forward.
///
/// 730.1a The phrases “day becomes night” and “night becomes day” refer to the game losing the
/// first designation and gaining the second one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomesNight {
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomesNight {
    const ID: terms::EventId = terms::EventId("730.1/becomes-night");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CAUSE);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::BecomesNight;

    #[test]
    fn becomes_night_args_are_bound() {
        let event = BecomesNight {
            cause: terms::EventId("502.2/day-night-check"),
        };
        assert_eq!(
            event.arg(BecomesNight::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "502.2/day-night-check"
            )))
        );
        assert_eq!(BecomesNight::ID, terms::EventId("730.1/becomes-night"));
        assert_eq!(
            BecomesNight::HOLDER,
            terms::ArgRef::Arg(BecomesNight::CAUSE)
        );
        assert_eq!(BecomesNight::args(), &[BecomesNight::CAUSE]);
    }
}
