use magic_vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn from_event<E: Event>(event: &E) -> Option<datalog::Candidate> {
    let mut arguments = Vec::new();
    for id in E::args() {
        let Some(value) = event.arg(*id) else {
            if E::ID == events::MoveToZone::ID && *id == events::MoveToZone::FROM {
                continue;
            }
            return None;
        };
        match value {
            rules::ArgValue::Entities(_) => return None,
            found => arguments.push(found),
        }
    }
    Some(datalog::Candidate {
        event: E::ID,
        arguments,
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use magic_vocabulary::logic::event::Event;

    use super::from_event;

    #[test]
    fn test_usage() {
        let card = Entity::PLACEHOLDER;
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let event = events::Play { card, player };
        assert_eq!(
            from_event(&event).unwrap(),
            datalog::Candidate {
                event: events::Play::ID,
                arguments: vec![
                    rules::ArgValue::Entity(card),
                    rules::ArgValue::Player(player),
                ],
            }
        );
    }

    #[test]
    fn a_move_without_a_prior_zone_keeps_its_candidate() {
        let object = Entity::PLACEHOLDER;
        let to = Entity::from_raw_u32(1).unwrap();
        let event = events::MoveToZone {
            exiled_by: None,
            object,
            to,
            from: None,
            cause: rules::EventId("111.1/create"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let candidate = from_event(&event).unwrap();
        assert_eq!(candidate.event, events::MoveToZone::ID);
        assert_eq!(
            candidate.arguments.len(),
            3,
            "400.7/111.1: a created object has no prior zone, but keeps its move candidate"
        );
        assert_eq!(
            candidate.arguments,
            vec![
                rules::ArgValue::Entity(object),
                rules::ArgValue::Entity(to),
                rules::ArgValue::Event(rules::EventId("111.1/create")),
            ]
        );
    }

    #[test]
    fn attack_keeps_its_attacker_and_player() {
        let attacker = Entity::from_raw_u32(1).unwrap();
        let player = players::PlayerId(Entity::from_raw_u32(2).unwrap());
        let event = events::Attack { attacker, player };
        let candidate = from_event(&event).unwrap();
        assert_eq!(candidate.event, events::Attack::ID);
        assert_eq!(
            candidate.arguments,
            vec![
                rules::ArgValue::Entity(attacker),
                rules::ArgValue::Player(player),
            ]
        );
    }

    #[test]
    fn blocker_attacker_and_player_stay_in_order() {
        let blocker = Entity::from_raw_u32(1).unwrap();
        let attacker = Entity::from_raw_u32(2).unwrap();
        let player = players::PlayerId(Entity::from_raw_u32(3).unwrap());
        let event = events::DeclareBlocker {
            blocker,
            attacker,
            player,
        };
        let candidate = from_event(&event).unwrap();
        assert_eq!(candidate.event, events::DeclareBlocker::ID);
        assert_eq!(
            candidate.arguments,
            vec![
                rules::ArgValue::Entity(blocker),
                rules::ArgValue::Entity(attacker),
                rules::ArgValue::Player(player),
            ]
        );
    }
}
