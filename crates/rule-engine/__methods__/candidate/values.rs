use frogmyr::Value;

use crate::legality;
use crate::rules;

pub fn values(candidate: &legality::Candidate) -> Option<(Value, Value, Value)> {
    let value = |argument: &rules::ArgValue| match argument {
        rules::ArgValue::Entity(found) => Some(Value::Entity(found.to_bits())),
        rules::ArgValue::Player(found) => Some(Value::Entity(found.to_bits())),
        rules::ArgValue::Amount(found) => Some(Value::Int(i64::from(*found))),
        rules::ArgValue::Event(found) => Some(Value::Sym(**found)),
        rules::ArgValue::Entities(_) => None,
    };
    let [first, second] = candidate.arguments.as_slice() else {
        return None;
    };
    Some((Value::Sym(*candidate.event), value(first)?, value(second)?))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Value;

    use crate::events;
    use crate::legality::Candidate;
    use crate::players;
    use vocabulary::rules::traits::event::Event;

    use super::values;

    #[test]
    fn test_usage() {
        let card = Entity::PLACEHOLDER;
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let candidate = Candidate::from_event(&events::Play { card, player }).unwrap();
        assert_eq!(
            values(&candidate),
            Some((
                Value::Sym(*events::Play::ID),
                Value::Entity(card.to_bits()),
                Value::Entity(player.to_bits()),
            ))
        );
    }

    #[test]
    fn single_argument_attack_has_no_triple() {
        let attacker = Entity::from_raw_u32(1).unwrap();
        let candidate = Candidate::from_event(&events::Attack { attacker }).unwrap();
        assert_eq!(values(&candidate), None);
    }
}
