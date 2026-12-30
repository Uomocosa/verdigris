use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn perform_continuous_effects(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    effect: &logic::Effect,
    permanent_target: Option<Entity>,
    affected: &[players::PlayerId],
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
    controller: terms::PlayerId,
    source: Entity,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    let duration = effect.duration.with_caster(controller);
    match kind {
        terms::EffectKind::ModifyPowerToughness { power, toughness } => {
            if let Some(target) = permanent_target {
                let signed = |value: &terms::Amount| match value {
                    terms::Amount::SignedFixed(fixed) => *fixed,
                    other => i32::try_from(amount(other.clone())).unwrap_or(i32::MAX),
                };
                let power = signed(power);
                let toughness = signed(toughness);
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::ModifyPowerToughness(events::ModifyPowerToughness {
                        target,
                        power,
                        toughness,
                        duration,
                        cause,
                    }),
                ));
            }
        }
        terms::EffectKind::GainKeyword(keyword) => {
            if let Some(target) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::GainKeyword(
                    events::GainKeyword {
                        target,
                        keyword: keyword.clone(),
                        duration,
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::ApplyModification(modification) => {
            if effect.target.is_none() && effect.object.is_none() && !affected.is_empty() {
                outputs.extend(performer.modification_outputs(
                    modification,
                    effect.duration,
                    affected,
                    cause,
                ));
            } else if let Some(target) = permanent_target {
                let mut modification = modification.clone();
                if let terms::Modification::Rule(terms::RuleChange {
                    change: terms::Change::MustBlock { attacker },
                    ..
                }) = &mut modification
                    && *attacker
                        == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY)
                {
                    *attacker = terms::ArgRef::Entity(source);
                }
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::ApplyModification(events::ApplyModification {
                        target: terms::ObjectOrPlayer::Object(target),
                        modification,
                        duration,
                        cause,
                    }),
                ));
            }
        }
        terms::EffectKind::BecomeColor(colors) => {
            if let Some(target) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::BecomeColor(
                    events::BecomeColor {
                        target,
                        colors: colors.clone(),
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::GainControl => {
            if let Some(target) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::GainControl(
                    events::GainControl {
                        object: target,
                        player: controller,
                        duration,
                    },
                )));
            }
        }
        terms::EffectKind::Untap => {
            if let Some(target) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Untap(
                    events::Untap {
                        permanent: target,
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

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::perform_continuous_effects;

    #[test]
    fn gain_control_and_untap_announce_their_events() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let permanent = bevy::prelude::Entity::PLACEHOLDER;
        let duration = terms::Duration::UntilEndOfTurn;
        let cause = rules::EventId("608.2/resolve");
        let gain = magic_vocabulary::logic::Effect {
            kind: terms::EffectKind::GainControl,
            follow_ups: [None, None, None, None],
            then: None,
            duration,
            target: None,
            affected: None,
            may: None,
            object: None,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::Draw {
                    drawn: Vec::new(),
                    player,
                    amount: 1,
                    cause: rules::EventId("121.1/draw"),
                };
                let _context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_continuous_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::GainControl,
                    &gain,
                    Some(permanent),
                    &[],
                    cause,
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                    player,
                    permanent,
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::GainControl(gained)) = &outputs[0]
                else {
                    panic!("expected a gain-control output");
                };
                assert_eq!(gained.object, permanent);
                assert_eq!(gained.player, player);
                assert_eq!(gained.duration, duration);

                let outputs = perform_continuous_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Untap,
                    &gain,
                    Some(permanent),
                    &[],
                    cause,
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                    player,
                    permanent,
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Untap(untapped)) = &outputs[0]
                else {
                    panic!("expected an untap output");
                };
                assert_eq!(untapped.permanent, permanent);
                assert_eq!(untapped.cause, cause);
            })
            .unwrap();
    }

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
                let _context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_continuous_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::ModifyPowerToughness {
                        power: terms::Amount::SignedFixed(1),
                        toughness: terms::Amount::SignedFixed(1),
                    },
                    &magic_vocabulary::logic::Effect {
                        kind: terms::EffectKind::ModifyPowerToughness {
                            power: terms::Amount::SignedFixed(1),
                            toughness: terms::Amount::SignedFixed(1),
                        },
                        follow_ups: [None, None, None, None],
                        then: None,
                        duration: terms::Duration::UntilEndOfTurn,
                        target: None,
                        affected: None,
                        may: None,
                        object: None,
                    },
                    None,
                    &[],
                    rules::EventId("608.2/resolve"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                    player,
                    bevy::prelude::Entity::PLACEHOLDER,
                );
                assert!(outputs.is_empty());
                let outputs = perform_continuous_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::ApplyModification(terms::Modification::Spell(Box::new(
                        effects::draw(1),
                    ))),
                    &magic_vocabulary::logic::Effect {
                        kind: terms::EffectKind::Nothing,
                        follow_ups: [None, None, None, None],
                        then: None,
                        duration: terms::Duration::UntilEndOfTurn,
                        target: None,
                        affected: None,
                        may: None,
                        object: None,
                    },
                    None,
                    &[player],
                    rules::EventId("608.2/resolve"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                    player,
                    bevy::prelude::Entity::PLACEHOLDER,
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::ApplyModification(applied)) =
                    &outputs[0]
                else {
                    panic!("expected a player modification output");
                };
                assert_eq!(applied.target, terms::ObjectOrPlayer::Player(player));
            })
            .unwrap();
    }
}
