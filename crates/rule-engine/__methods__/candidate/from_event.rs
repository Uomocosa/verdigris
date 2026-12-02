use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn from_event<E: Event>(event: &E) -> Option<legality::Candidate> {
    let mut arguments = Vec::new();
    for id in E::args() {
        match event.arg(*id)? {
            rules::ArgValue::Entities(_) => return None,
            found => arguments.push(found),
        }
    }
    Some(legality::Candidate {
        event: E::ID,
        arguments,
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;

    use super::from_event;

    #[test]
    fn test_usage() {
        let card = Entity::PLACEHOLDER;
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let event = events::Play { card, player };
        assert_eq!(
            from_event(&event).unwrap(),
            legality::Candidate {
                event: events::Play::ID,
                arguments: vec![
                    rules::ArgValue::Entity(card),
                    rules::ArgValue::Player(player),
                ],
            }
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
