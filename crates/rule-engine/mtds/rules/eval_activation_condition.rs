use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Value;
use vocabulary::logic::Event;
use vocabulary::logic::event_args::EventArgs;
use vocabulary::terms;

use crate::abilities;
use crate::cards;
use crate::events;
use crate::legality;
use crate::rules;
use crate::zones;

pub fn eval_activation_condition<E: EventArgs>(
    rules: &rules::Rules,
    condition: &rules::Condition,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    if let rules::Condition::ControllerIs(reference) = condition {
        return rules.resolve(*reference, event).and_then(|value| value.player()).is_some_and(
            |player| {
                viewpoint
                    .or_else(|| event.arg(events::Activate::PERMANENT).and_then(|v| v.entity()))
                    .and_then(|subject| rules.entities.get(subject).ok())
                    .and_then(|found| {
                        found.get::<cards::Controller>().map(|controller| **controller == player)
                    })
                    .unwrap_or(false)
            },
        );
    }
    let ability_arg = match condition {
        rules::Condition::ActivationIsManaAbility(id)
        | rules::Condition::ActivationTiming(id, _)
        | rules::Condition::ActivationPermanentKind(id, _)
        | rules::Condition::ActivationLimitIs(id, _)
        | rules::Condition::ActivationWasUsed(id, _) => *id,
        _ => return false,
    };
    let Some(permanent) = event.arg(events::Activate::PERMANENT).and_then(|v| v.entity()) else {
        return false;
    };
    let Some(index) = event.arg(ability_arg).and_then(|value| value.amount()) else {
        return false;
    };
    let Ok(found) = rules.entities.get(permanent) else {
        return false;
    };
    let (Some(definition), Some(in_zone)) = (
        found.get::<cards::CardDefinition>(),
        found.get::<zones::InZone>(),
    ) else {
        return false;
    };
    let Some(ability) = legality::DatalogLegality::ordered_activated_abilities(definition)
        .into_iter()
        .nth(usize::try_from(index).unwrap_or(usize::MAX))
    else {
        return false;
    };
    let (zone, timing, cost, limit) = match &ability {
        abilities::ActivatedAbility::Mana {
            cost, zone, timing, ..
        } => (*zone, *timing, *cost, terms::ActivationLimit::Unlimited),
        abilities::ActivatedAbility::Effect {
            cost,
            zone,
            timing,
            instructions,
            ..
        } => (*zone, *timing, *cost, instructions.limit),
    };
    if !rules.zones.contains(zone, **in_zone) {
        return false;
    }
    match condition {
        rules::Condition::ActivationIsManaAbility(_) => {
            matches!(ability, abilities::ActivatedAbility::Mana { .. })
        }
        rules::Condition::ActivationTiming(_, wanted) => timing == *wanted,
        rules::Condition::ActivationPermanentKind(_, wanted) => cost.permanent == Some(*wanted),
        rules::Condition::ActivationLimitIs(_, wanted) => limit == *wanted,
        rules::Condition::ActivationWasUsed(_, window) => {
            let Ok(history) = rules.history.single() else {
                return false;
            };
            let current_turn = rules.state.single().map_or(0, |state| state.turn.number);
            let mut activations: BTreeMap<(u32, u32), BTreeMap<&str, Value>> = BTreeMap::new();
            for row in &history.happened_rows {
                if row.event == *events::Activate::ID {
                    activations.entry((row.turn, row.seq)).or_default().insert(row.arg, row.value);
                }
            }
            let wanted_permanent = Value::Entity(permanent.to_bits());
            let wanted_ability = Value::Int(i64::from(index));
            #[rustfmt::skip]
            bevy::log::trace!(target: "verdigris::602.2", ?window, rows = activations.len(), current_turn, "activation history lookup");
            activations.iter().any(|((turn, _), args)| {
                let in_window = match window {
                    terms::Window::ThisTurn => *turn == current_turn,
                    terms::Window::Ever => true,
                    terms::Window::ThisCombat | terms::Window::SinceBeginningOfYourLast(_) => false,
                };
                in_window
                    && args.get(*events::Activate::PERMANENT) == Some(&wanted_permanent)
                    && args.get(*events::Activate::ABILITY) == Some(&wanted_ability)
            })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use vocabulary::terms::{ActivationLimit, PermanentActivation, Timing, Window};

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing;
    use crate::testing::*;

    use super::eval_activation_condition;

    const USHER: testing::Card =
        testing::Card::from_reference(vocabulary::testing::USHER_OF_THE_FALLEN);
    const HAZARD: testing::Card =
        testing::Card::from_reference(vocabulary::testing::HAZARD_OF_THE_DUNES);

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([LLANOWAR_ELVES]), P2]);
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let activate = events::Activate {
            permanent: *elf,
            player: p1.id,
            permanent_symbols: 1,
            ability: 0,
        };
        let is_mana = rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_activation_condition(
                    &answers, &is_mana, &activate, None
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn per_ability_facts_are_evaluated_from_the_event() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, DISOWNED_ANCESTOR, HATEFLAYER, USHER, HAZARD]),
            P2,
        ]);
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [usher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(USHER)?;
        let [hazard] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HAZARD)?;
        let activate = move |permanent, ability| events::Activate {
            permanent,
            player: p1.id,
            permanent_symbols: 1,
            ability,
        };
        let (elf, ancestor, hateflayer) = (*elf, *ancestor, *hateflayer);
        let (usher, hazard) = (*usher, *hazard);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let holds = |condition: &rules::Condition, event: &events::Activate| {
                    eval_activation_condition(&answers, condition, event, None)
                };
                let is_mana = rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY);
                assert!(holds(&is_mana, &activate(elf, 0)));
                assert!(!holds(&is_mana, &activate(ancestor, 0)));
                let sorcery =
                    rules::Condition::ActivationTiming(events::Activate::ABILITY, Timing::Sorcery);
                assert!(holds(&sorcery, &activate(ancestor, 0)));
                assert!(!holds(&sorcery, &activate(elf, 0)));
                let untap = rules::Condition::ActivationPermanentKind(
                    events::Activate::ABILITY,
                    PermanentActivation::Untap,
                );
                assert!(holds(&untap, &activate(hateflayer, 0)));
                assert!(!holds(&untap, &activate(elf, 0)));
                let once_each_turn = rules::Condition::ActivationLimitIs(
                    events::Activate::ABILITY,
                    ActivationLimit::OnceEachTurn,
                );
                assert!(holds(&once_each_turn, &activate(usher, 0)));
                let once = rules::Condition::ActivationLimitIs(
                    events::Activate::ABILITY,
                    ActivationLimit::Once,
                );
                assert!(holds(&once, &activate(hazard, 0)));
                assert!(!holds(&once, &activate(elf, 0)));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn controller_is_compares_the_subjects_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([LLANOWAR_ELVES]), P2]);
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let own = events::Activate {
            permanent: *elf,
            player: p1.id,
            permanent_symbols: 1,
            ability: 0,
        };
        let foreign = events::Activate {
            player: p2.id,
            ..own
        };
        let controller =
            rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_activation_condition(
                    &answers,
                    &controller,
                    &own,
                    Some(*elf)
                ));
                assert!(!eval_activation_condition(
                    &answers,
                    &controller,
                    &foreign,
                    Some(*elf)
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn activation_was_used_reads_recorded_activations() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([DISOWNED_ANCESTOR, GRIZZLY_BEARS]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.activate_ability(ancestor.activated_ability())])?;
        game.tick();
        let activate = move |permanent| events::Activate {
            permanent,
            player: p1.id,
            permanent_symbols: 0,
            ability: 0,
        };
        let (ancestor, bears) = (*ancestor, *bears);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let this_turn = rules::Condition::ActivationWasUsed(
                    events::Activate::ABILITY,
                    Window::ThisTurn,
                );
                assert!(eval_activation_condition(
                    &answers,
                    &this_turn,
                    &activate(ancestor),
                    None
                ));
                assert!(!eval_activation_condition(
                    &answers,
                    &this_turn,
                    &activate(bears),
                    None
                ));
                let ever =
                    rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::Ever);
                assert!(eval_activation_condition(
                    &answers,
                    &ever,
                    &activate(ancestor),
                    None
                ));
            })
            .unwrap();
        Ok(())
    }
}
