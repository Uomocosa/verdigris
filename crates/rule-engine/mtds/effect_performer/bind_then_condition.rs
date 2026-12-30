use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_then_condition(
    performer: &rules::EffectPerformer,
    condition: &logic::Condition,
    source: Entity,
    chosen: Option<Entity>,
) -> logic::Condition {
    let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
    let bind = |reference: terms::ArgRef| match reference {
        r if r == this => terms::ArgRef::Entity(source),
        terms::ArgRef::Chosen => chosen.map_or(reference, terms::ArgRef::Entity),
        _ => reference,
    };
    match condition {
        logic::Condition::Of(role, inner) => logic::Condition::Of(
            bind(*role),
            Box::new(performer.bind_then_condition(inner, source, chosen)),
        ),
        logic::Condition::Is(role) => logic::Condition::Is(bind(*role)),
        logic::Condition::All(conditions) => logic::Condition::All(
            conditions
                .iter()
                .map(|inner| performer.bind_then_condition(inner, source, chosen))
                .collect(),
        ),
        logic::Condition::Any(conditions) => logic::Condition::Any(
            conditions
                .iter()
                .map(|inner| performer.bind_then_condition(inner, source, chosen))
                .collect(),
        ),
        logic::Condition::Not(inner) => logic::Condition::Not(Box::new(
            performer.bind_then_condition(inner, source, chosen),
        )),
        other => (*other).clone(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use magic_vocabulary::logic;
    use magic_vocabulary::terms;

    use super::bind_then_condition;

    #[test]
    fn test_usage() {
        let source = Entity::from_raw_u32(1).unwrap();
        let other = Entity::from_raw_u32(2).unwrap();
        let performer = rules::EffectPerformer;
        let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
        assert_eq!(
            bind_then_condition(&performer, &logic::Condition::Is(this), source, None),
            logic::Condition::Is(terms::ArgRef::Entity(source)),
            "the source replaces the spell-or-ability reference"
        );
        assert_eq!(
            bind_then_condition(
                &performer,
                &logic::Condition::Is(terms::ArgRef::Chosen),
                source,
                Some(other)
            ),
            logic::Condition::Is(terms::ArgRef::Entity(other)),
            "the chosen object replaces the chosen reference"
        );
        assert_eq!(
            bind_then_condition(
                &performer,
                &logic::Condition::Not(Box::new(logic::Condition::Is(this))),
                source,
                None
            ),
            logic::Condition::Not(Box::new(logic::Condition::Is(terms::ArgRef::Entity(
                source
            )))),
            "binding recurses under Not"
        );
    }
}
