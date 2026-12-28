use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_special_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    permanent_target: Option<Entity>,
    cause: rules::EventId,
    then: Option<&logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let creator = affected.first().copied().unwrap_or(context.controller);
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::CreateTokens {
            count,
            definition,
            enters_tapped,
            attacking,
        } => {
            outputs.push(rules::EffectOutput::CreateTokens {
                count: performer.resolve_amount(count, context),
                definition: definition.clone(),
                owner: creator,
                enters_tapped: *enters_tapped,
                attacking: attacking
                    .as_ref()
                    .and_then(|reference| performer.attacking_player(reference, context)),
                then: then.map(|effect| Box::new(effect.clone())),
            });
        }
        terms::EffectKind::CreateCopyTokens {
            count,
            source,
            colors,
            additional_subtypes,
            power_toughness,
            no_mana_cost,
            keyword_grants,
            enters_tapped,
            attacking,
        } => {
            if let Some(definition) = performer.copied_definition(
                context,
                source,
                colors.as_ref(),
                additional_subtypes,
                power_toughness.as_ref(),
                *no_mana_cost,
                keyword_grants,
            ) {
                outputs.push(rules::EffectOutput::CreateCopyTokens {
                    count: performer.resolve_amount(count, context),
                    definition,
                    owner: creator,
                    enters_tapped: *enters_tapped,
                    attacking: attacking
                        .as_ref()
                        .and_then(|reference| performer.attacking_player(reference, context)),
                    then: then.map(|effect| Box::new(effect.clone())),
                });
            }
        }
        terms::EffectKind::CopyCard => {
            if let Some(object) = permanent_target
                && let Ok(definition) = context.answers.definitions.get(object)
                && let Ok(zone) = context.answers.in_zone.get(object)
            {
                outputs.push(rules::EffectOutput::CreateCardCopy {
                    definition: definition.clone(),
                    owner: context.controller,
                    zone: **zone,
                    then: then.map(|effect| Box::new(effect.clone())),
                });
            }
        }
        terms::EffectKind::CopySpell { count, except } => {
            outputs.extend(performer.copy_spell_outputs(count, creator, *except, context, cause));
        }
        terms::EffectKind::PutIntoZone {
            zone,
            counters,
            from,
            tapped,
            enters_face,
        } => outputs.extend(performer.move_to_zone(
            context,
            permanent_target,
            zone,
            counters,
            from.as_ref(),
            *tapped,
            *enters_face,
            cause,
            then,
        )),
        terms::EffectKind::RegenerationApplied
        | terms::EffectKind::RemoveAllDamage
        | terms::EffectKind::BeginTheGameOnTheBattlefield => {
            if let Some(output) =
                performer.single_object_output(kind, context, permanent_target, cause)
            {
                outputs.push(output);
            }
        }
        _ => {}
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::perform_special_effects;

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
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_special_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::BeginTheGameOnTheBattlefield,
                    &context,
                    &[player],
                    None,
                    rules::EventId("608.2/resolve"),
                    None,
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
