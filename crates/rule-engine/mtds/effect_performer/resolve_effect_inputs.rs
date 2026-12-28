use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::ArgValue;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn resolve_effect_inputs<E: Event>(
    _performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> (Vec<players::PlayerId>, Option<Entity>, Option<Entity>) {
    let answers = context.answers;
    let resolve = |reference: terms::ArgRef| -> Option<ArgValue> {
        answers.resolve(reference, context.event).or_else(|| match reference {
            terms::ArgRef::Created | terms::ArgRef::Chosen => {
                (!context.created.is_empty()).then(|| ArgValue::Entities(context.created.clone()))
            }
            terms::ArgRef::LookedOne => {
                context.created.first().map(|picked| ArgValue::Entities(vec![*picked]))
            }
            terms::ArgRef::LookedRest => {
                context.created.get(1..).map(|rest| ArgValue::Entities(rest.to_vec()))
            }
            terms::ArgRef::ExiledLast => {
                context.created.last().map(|last| ArgValue::Entities(vec![*last]))
            }
            terms::ArgRef::ExiledNotCast
            | terms::ArgRef::RevealedChosen
            | terms::ArgRef::RevealedNotCast => {
                (!context.created.is_empty()).then(|| ArgValue::Entities(context.created.clone()))
            }
            terms::ArgRef::TopCardOfLibrary { .. } => None,
            terms::ArgRef::ControllerOf(id) if id == events::AbilityContext::SPELL_OR_ABILITY => {
                Some(ArgValue::Player(context.controller))
            }
            terms::ArgRef::SourceOf(id) if id == events::AbilityContext::SPELL_OR_ABILITY => {
                Some(ArgValue::Entity(context.source))
            }
            _ if reference == terms::arg_ref::HOOKED_PLAYER => {
                Some(ArgValue::Player(context.controller))
            }
            terms::ArgRef::EachPlayer => {
                context.players.first().map(|player| ArgValue::Player(*player))
            }
            _ => None,
        })
    };
    let as_player = |value: Option<ArgValue>| -> Option<players::PlayerId> {
        match value {
            Some(ArgValue::Player(player)) => Some(player),
            Some(ArgValue::Entity(entity)) => Some(players::PlayerId(entity)),
            Some(ArgValue::ObjectOrPlayer(found)) => Some(players::PlayerId(found.entity())),
            Some(ArgValue::Entities(entities)) => {
                entities.first().map(|entity| players::PlayerId(*entity))
            }
            _ => None,
        }
    };
    let as_entity = |value: Option<ArgValue>| -> Option<Entity> {
        match value {
            Some(ArgValue::Entity(entity)) => Some(entity),
            Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
            Some(ArgValue::Player(player)) => Some(*player),
            Some(ArgValue::Entities(entities)) => entities.first().copied(),
            _ => None,
        }
    };
    let in_game: Vec<players::PlayerId> = answers
        .entities
        .iter()
        .filter_map(|entity| {
            entity.get::<players::Player>().map(|_| players::PlayerId(entity.id()))
        })
        .collect();
    let hooked_player_effect = context.hooked.is_some()
        && matches!(
            effect.kind,
            terms::EffectKind::Draw(_)
                | terms::EffectKind::Mill(_)
                | terms::EffectKind::LoseLife(_)
                | terms::EffectKind::GainLife(_)
                | terms::EffectKind::Discard(_)
        );
    let affected: Vec<players::PlayerId> = if context.players.is_empty() {
        match effect.affected {
            None if hooked_player_effect => {
                as_player(resolve(terms::arg_ref::HOOKED_PLAYER)).into_iter().collect()
            }
            Some(terms::Subject::An(set)) if context.hooked.is_some() => {
                set.resolve(None, &in_game)
            }
            None | Some(terms::Subject::An(_)) => Vec::new(),
            Some(terms::Subject::Each(set)) => set.resolve(Some(context.controller), &in_game),
            Some(terms::Subject::One(reference)) => {
                as_player(resolve(reference)).into_iter().collect()
            }
        }
    } else {
        context.players.to_vec()
    };
    let permanent_target = effect
        .object
        .and_then(|reference| as_entity(resolve(reference)))
        .or(context.battlefield_target);
    let object = permanent_target.or(context.chosen_target);
    (affected, permanent_target, object)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::resolve_effect_inputs;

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
                let effect = vocabulary::logic::Effect {
                    kind: terms::EffectKind::Discard(terms::Amount::Fixed(7)),
                    follow_ups: [None, None, None, None],
                    then: None,
                    duration: terms::Duration::Instant,
                    target: None,
                    affected: None,
                    may: None,
                    object: None,
                };
                let (affected, _, _) =
                    resolve_effect_inputs(&rules::EffectPerformer, &effect, &context);
                assert_eq!(affected, vec![player]);
            })
            .unwrap();
    }
}
