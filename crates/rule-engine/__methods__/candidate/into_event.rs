use vocabulary::rules::traits::event::Event;

use crate::legality;

pub fn into_event<E: Event>(candidate: &legality::Candidate) -> Option<E> {
    if candidate.event != E::ID {
        return None;
    }
    E::from_args(&candidate.arguments)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::legality::Candidate;
    use crate::players;

    use super::into_event;

    #[test]
    fn test_usage() {
        let card = Entity::PLACEHOLDER;
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let event = events::Cast {
            spell: card,
            caster: player,
        };
        let candidate = Candidate::from_event(&event).unwrap();
        assert_eq!(into_event::<events::Cast>(&candidate), Some(event));
    }

    #[test]
    fn wrong_event_type_is_none() {
        let card = Entity::PLACEHOLDER;
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let candidate = Candidate::from_event(&events::Play { card, player }).unwrap();
        assert_eq!(into_event::<events::Cast>(&candidate), None);
    }

    #[test]
    fn attacker_round_trips_with_its_player() {
        let attacker = Entity::from_raw_u32(1).unwrap();
        let player = players::PlayerId(Entity::from_raw_u32(2).unwrap());
        let candidate = Candidate::from_event(&events::Attack { attacker, player }).unwrap();
        assert_eq!(
            into_event::<events::Attack>(&candidate),
            Some(events::Attack { attacker, player })
        );
    }
}
