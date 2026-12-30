use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_game_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let with_fallback = |affected: &[players::PlayerId]| -> Vec<players::PlayerId> {
        if affected.is_empty() {
            vec![context.controller]
        } else {
            affected.to_vec()
        }
    };
    let spell = performer.spell_of(context);
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::WinTheGame => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::WinGame(
                events::WinGame {
                    player: context.controller,
                },
            )));
        }
        terms::EffectKind::AdditionalPhase(phase) => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::AddPhase(
                events::AddPhase {
                    player: context.controller,
                    phase: *phase,
                },
            )));
        }
        terms::EffectKind::ExtraTurn => {
            for player in with_fallback(affected) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::AddTurn(
                    events::AddTurn { player, cause },
                )));
            }
        }
        terms::EffectKind::LoseTheGame => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::LoseGame(
                events::LoseGame {
                    player: affected.first().copied().unwrap_or(context.controller),
                },
            )));
        }
        terms::EffectKind::OpenAttraction => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::OpenAttraction(
                events::OpenAttraction {
                    player: context.controller,
                    cause,
                },
            )));
        }
        terms::EffectKind::ExileFromTop { zone, until, then } => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::ExileFromTop(
                events::ExileFromTop {
                    player: context.controller,
                    cause,
                    source: context.source,
                    spell,
                    zone: *zone,
                    until: until.clone(),
                    then: then.clone(),
                    exiled: Vec::new(),
                },
            )));
        }
        terms::EffectKind::LookAtTop { count, zone, then } => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::LookAtTop(
                events::LookAtTop {
                    player: context.controller,
                    cause,
                    source: context.source,
                    spell,
                    count: *count,
                    zone: *zone,
                    then: then.clone(),
                    pair: context.pair,
                    looked: Vec::new(),
                },
            )));
        }
        terms::EffectKind::RevealTop {
            count,
            zone,
            filter,
            then,
        } => {
            outputs.push(rules::EffectOutput::Event(rules::AnyEvent::RevealTop(
                events::RevealTop {
                    player: context.controller,
                    cause,
                    source: context.source,
                    spell,
                    count: *count,
                    zone: *zone,
                    filter: filter.clone(),
                    then: then.clone(),
                    revealed: Vec::new(),
                },
            )));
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
    use magic_vocabulary::terms;

    use super::perform_game_effects;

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
                let outputs = perform_game_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::WinTheGame,
                    &context,
                    &[],
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
