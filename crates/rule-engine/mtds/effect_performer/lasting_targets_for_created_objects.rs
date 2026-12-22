use bevy::prelude::Entity;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

use crate::rules;

pub fn lasting_targets_for_created_objects<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
) -> Vec<Option<Entity>> {
    let names_each_created_object =
        effect.object == Some(terms::ArgRef::Created) && !context.created.is_empty();
    let is_lasting_effect_kind = matches!(
        kind,
        terms::EffectKind::GainKeyword(_)
            | terms::EffectKind::ApplyModification(_)
            | terms::EffectKind::ModifyPowerToughness { .. }
            | terms::EffectKind::ModifyVariablePowerToughness { .. }
            | terms::EffectKind::BecomeColor(_)
            | terms::EffectKind::GainControl
            | terms::EffectKind::Untap
    );
    let is_counter_effect_kind = matches!(
        kind,
        terms::EffectKind::PutCounters { .. } | terms::EffectKind::RemoveCounters { .. }
    );
    if names_each_created_object && is_lasting_effect_kind {
        context.created.iter().map(|token| Some(*token)).collect()
    } else if is_counter_effect_kind && !context.chosen_targets.is_empty() {
        context.chosen_targets.iter().map(|target| Some(*target)).collect()
    } else {
        vec![permanent_target]
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use vocabulary::terms;

    use super::lasting_targets_for_created_objects;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let kind = terms::EffectKind::Untap;
        let mut effect = effects::draw(1);
        effect.object = Some(terms::ArgRef::Created);
        let first_created = Entity::from_raw_u32(1).unwrap();
        let second_created = Entity::from_raw_u32(2).unwrap();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let base_context = EffectContext::for_event(&event, &answers, &[], &[]);
                let context = base_context.with_created(vec![first_created, second_created]);
                let targets = lasting_targets_for_created_objects(
                    &rules::EffectPerformer,
                    &kind,
                    &effect,
                    &context,
                    None,
                );
                assert_eq!(targets, vec![Some(first_created), Some(second_created)]);
            })
            .unwrap();
    }
}
