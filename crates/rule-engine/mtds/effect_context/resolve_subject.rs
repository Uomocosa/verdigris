use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn resolve_subject<E: Event>(
    context: &rules::EffectContext<'_, E>,
    subject: &terms::Subject,
) -> Vec<players::PlayerId> {
    let resolve = |reference: terms::ArgRef| -> Option<ArgValue> {
        context.answers.resolve(reference, context.event).or_else(|| match reference {
            terms::ArgRef::ControllerOf(id) if id == events::AbilityContext::SPELL_OR_ABILITY => {
                Some(ArgValue::Player(context.controller))
            }
            terms::ArgRef::SourceOf(id) if id == events::AbilityContext::SPELL_OR_ABILITY => {
                Some(ArgValue::Entity(context.source))
            }
            terms::ArgRef::EachPlayer => {
                context.players.first().map(|player| ArgValue::Player(*player))
            }
            _ if reference == terms::arg_ref::HOOKED_PLAYER => {
                Some(ArgValue::Player(context.controller))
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
    let mut in_game: Vec<players::PlayerId> = context
        .answers
        .entities
        .iter()
        .filter_map(|entity| {
            entity.get::<players::Player>().map(|_| players::PlayerId(entity.id()))
        })
        .collect();
    if let Some(order) = context.answers.turn_order.iter().next() {
        in_game.sort_by_key(|player| {
            order.iter().position(|candidate| candidate == player).unwrap_or(usize::MAX)
        });
    }
    match subject {
        terms::Subject::One(reference) => as_player(resolve(*reference)).into_iter().collect(),
        terms::Subject::Each(logic::Players::OtherThan(excluded)) => {
            let excluded = as_player(resolve(*excluded));
            logic::Players::Opponents
                .resolve(Some(context.controller), &in_game)
                .into_iter()
                .filter(|candidate| Some(*candidate) != excluded)
                .collect()
        }
        terms::Subject::Each(set) => set.resolve(Some(context.controller), &in_game),
        terms::Subject::An(set) if context.hooked.is_some() => set.resolve(None, &in_game),
        terms::Subject::An(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use magic_vocabulary::terms;
    use magic_vocabulary::terms::arg_ref::HOOKED_PLAYER;

    use super::resolve_subject;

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
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    resolve_subject(&context, &terms::Subject::from(HOOKED_PLAYER)),
                    vec![player]
                );
            })
            .unwrap();
    }
}
