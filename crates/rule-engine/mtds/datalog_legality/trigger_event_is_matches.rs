use vocabulary::logic::event::Event;

use crate::events;
use crate::rules;

pub fn trigger_event_is_matches(
    id: &rules::EventId,
    holder: &rules::ArgRef,
    subject: &'static str,
) -> bool {
    use crate::legality::DatalogLegality as L;

    let expected = if subject == L::SPELL_VAR {
        Some((events::Cast::ID, events::Cast::SPELL))
    } else if subject == L::CASTER_VAR {
        Some((events::Cast::ID, events::Cast::CASTER))
    } else if subject == L::ATTACKER_VAR {
        Some((events::Attack::ID, events::Attack::ATTACKER))
    } else if subject == L::ATTACKED_PLAYER_VAR {
        Some((events::Attack::ID, events::Attack::PLAYER))
    } else {
        None
    };
    match (expected, holder) {
        (Some((event_id, arg)), rules::ArgRef::Arg(found)) => *id == event_id && *found == arg,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use vocabulary::logic::event::Event;

    use crate::events;
    use crate::rules;

    use super::trigger_event_is_matches;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        assert!(trigger_event_is_matches(
            &events::Cast::ID,
            &rules::ArgRef::Arg(events::Cast::SPELL),
            L::SPELL_VAR,
        ));
        assert!(trigger_event_is_matches(
            &events::Cast::ID,
            &rules::ArgRef::Arg(events::Cast::CASTER),
            L::CASTER_VAR,
        ));
        assert!(!trigger_event_is_matches(
            &events::Cast::ID,
            &rules::ArgRef::Arg(events::Cast::SPELL),
            L::CASTER_VAR,
        ));
        assert!(!trigger_event_is_matches(
            &events::Play::ID,
            &rules::ArgRef::Arg(events::Cast::SPELL),
            L::SPELL_VAR,
        ));
        assert!(trigger_event_is_matches(
            &events::Attack::ID,
            &rules::ArgRef::Arg(events::Attack::ATTACKER),
            L::ATTACKER_VAR,
        ));
        assert!(trigger_event_is_matches(
            &events::Attack::ID,
            &rules::ArgRef::Arg(events::Attack::PLAYER),
            L::ATTACKED_PLAYER_VAR,
        ));
        assert!(!trigger_event_is_matches(
            &events::Attack::ID,
            &rules::ArgRef::Arg(events::Attack::ATTACKER),
            L::ATTACKED_PLAYER_VAR,
        ));
    }
}
