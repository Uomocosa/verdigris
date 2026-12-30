use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_each_object_condition(
    performer: &rules::EffectPerformer,
    condition: &logic::Condition,
    object: Entity,
) -> logic::Condition {
    let bind = |reference: terms::ArgRef| {
        if reference == terms::ArgRef::EachObject {
            terms::ArgRef::Entity(object)
        } else {
            reference
        }
    };
    match condition {
        logic::Condition::Of(role, inner) => logic::Condition::Of(
            bind(*role),
            Box::new(performer.bind_each_object_condition(inner, object)),
        ),
        logic::Condition::Is(role) => logic::Condition::Is(bind(*role)),
        logic::Condition::All(conditions) => logic::Condition::All(
            conditions
                .iter()
                .map(|inner| performer.bind_each_object_condition(inner, object))
                .collect(),
        ),
        logic::Condition::Any(conditions) => logic::Condition::Any(
            conditions
                .iter()
                .map(|inner| performer.bind_each_object_condition(inner, object))
                .collect(),
        ),
        logic::Condition::Not(inner) => logic::Condition::Not(Box::new(
            performer.bind_each_object_condition(inner, object),
        )),
        other => (*other).clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic;
    use magic_vocabulary::terms;

    use super::bind_each_object_condition;

    #[test]
    fn test_usage() {
        let (_game, [_, p2]) = MockGame::new([P1, P2]);
        let performer = rules::EffectPerformer;
        let condition = logic::Condition::Is(terms::ArgRef::EachObject);
        assert_eq!(
            bind_each_object_condition(&performer, &condition, *p2.id),
            logic::Condition::Is(terms::ArgRef::Entity(*p2.id)),
            "the round's object replaces EachObject"
        );
    }
}
