use crate::events;
use crate::logic;
use crate::terms;

pub fn must_attack_player(who: terms::ArgRef, defender: terms::ArgRef) -> logic::Lasting {
    who.apply(terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::Attack>(),
        change: terms::Change::MustAttack { defender },
    }))
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::must_attack_player;

    #[test]
    fn test_usage() {
        let who = terms::ArgRef::Created;
        let defender = terms::ArgRef::Entity(bevy::prelude::Entity::from_raw_u32(1).unwrap());
        let lasting = must_attack_player(who, defender);
        assert_eq!(
            lasting.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::MustAttack { defender },
            }))
        );
        assert_eq!(lasting.object, Some(who));
    }
}
