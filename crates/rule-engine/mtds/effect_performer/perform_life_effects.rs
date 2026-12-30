use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_life_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
    then: Option<&logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let with_fallback = |affected: &[players::PlayerId]| -> Vec<players::PlayerId> {
        if affected.is_empty() {
            vec![context.controller]
        } else {
            affected.to_vec()
        }
    };
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::Draw(count) => {
            for player in with_fallback(affected) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Draw(
                    events::Draw {
                        drawn: Vec::new(),
                        player,
                        amount: amount(count.clone()),
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::Mill(count) => {
            for player in with_fallback(affected) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Mill(
                    events::Mill {
                        player,
                        amount: amount(count.clone()),
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::LoseLife(to_lose) => {
            let held_then = match then {
                Some(follow_up) if performer.reads_total_lost(follow_up) => Some(Box::new(
                    performer.bind_then_source(follow_up, context.source, context.chosen_target),
                )),
                _ => None,
            };
            for player in affected {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::LoseLife(
                    events::LoseLife {
                        player: *player,
                        amount: amount(to_lose.clone()),
                        spell: performer.spell_of(context),
                        source: context.source,
                        controller: context.controller,
                        cause,
                        then: held_then.clone(),
                    },
                )));
            }
        }
        terms::EffectKind::GainLife(to_gain) => {
            for player in with_fallback(affected) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::GainLife(
                    events::GainLife {
                        player,
                        amount: amount(to_gain.clone()),
                    },
                )));
            }
        }
        terms::EffectKind::IncreaseSpeed(to_increase) => {
            for player in with_fallback(affected) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::IncreaseSpeed(
                    events::IncreaseSpeed {
                        player,
                        amount: amount(to_increase.clone()),
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::SetLifeTotal(total) => {
            for player in affected {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::SetLifeTotal(
                    events::SetLifeTotal {
                        player: *player,
                        total: *total,
                        cause,
                    },
                )));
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
    use magic_vocabulary::terms;

    use super::perform_life_effects;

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
                let outputs = perform_life_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Draw(terms::Amount::Fixed(2)),
                    &context,
                    &[player],
                    rules::EventId("608.2/resolve"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        terms::Amount::SignedFixed(_)
                        | terms::Amount::FromArg(_)
                        | terms::Amount::Characteristic(_)
                        | terms::Amount::TappedCreaturePower
                        | terms::Amount::Count(_)
                        | terms::Amount::Minus(..)
                        | terms::Amount::Times(..)
                        | terms::Amount::PaidAdditionalCost { .. }
                        | terms::Amount::EnteringChoiceCount { .. }
                        | terms::Amount::Counters { .. }
                        | terms::Amount::ColorsOfManaSpent
                        | terms::Amount::HappenedCount { .. }
                        | terms::Amount::ChosenAsEntersCount
                        | terms::Amount::ChosenVariable(_)
                        | terms::Amount::PhyrexianLifePaid
                        | terms::Amount::LifeLostByPreviousEffect
                        | terms::Amount::OfPlayer(_)
                        | terms::Amount::EnteringCounters(_) => 0,
                    },
                    None,
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
