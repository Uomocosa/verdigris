use frogmyr::Value;

use crate::datalog;
use crate::rules;

pub fn values(candidate: &datalog::Candidate) -> Option<(Value, Value, Value)> {
    let value = |argument: &rules::ArgValue| match argument {
        rules::ArgValue::Entity(found) => Some(Value::Entity(found.to_bits())),
        rules::ArgValue::ObjectOrPlayer(found) => Some(Value::Entity(found.entity().to_bits())),
        rules::ArgValue::Player(found) => Some(Value::Entity(found.to_bits())),
        rules::ArgValue::Amount(found) => Some(Value::Int(i64::from(*found))),
        rules::ArgValue::Event(found) => Some(Value::Sym(**found)),
        rules::ArgValue::Counter(found) => Some(Value::Sym(**found)),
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

    use crate::datalog::Candidate;
    use crate::events;
    use crate::players;
    use magic_vocabulary::logic::event::Event;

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
    fn two_argument_attack_has_a_triple() {
        let attacker = Entity::from_raw_u32(1).unwrap();
        let player = players::PlayerId(Entity::from_raw_u32(2).unwrap());
        let candidate = Candidate::from_event(&events::Attack { attacker, player }).unwrap();
        assert_eq!(
            values(&candidate),
            Some((
                Value::Sym(*events::Attack::ID),
                Value::Entity(attacker.to_bits()),
                Value::Entity(player.to_bits()),
            ))
        );
    }
}
