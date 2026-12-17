use bevy::prelude::{Commands, Local, MessageReader, MessageWriter, ParamSet, ResMut};

use crate::Attempt;
use crate::Game;
use crate::May;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::events;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;
use crate::rust;
use vocabulary::logic::event::Event;

fn change_refers_to_amount(change: &rules::Change, amount: rules::ArgId) -> bool {
    match change {
        rules::Change::Instead { when, then, .. } | rules::Change::Hook { when, then, .. } => {
            condition_refers_to_amount(when, amount) || then_refers_to_amount(then, amount)
        }
        rules::Change::Modify { when, .. } => condition_refers_to_amount(when, amount),
        rules::Change::Prevent {
            when,
            amount: change_amount,
            ..
        } => {
            condition_refers_to_amount(when, amount)
                || matches!(change_amount, rules::Amount::FromArg(id) if *id == amount)
        }
        _ => false,
    }
}

fn condition_refers_to_amount(condition: &rules::Condition, amount: rules::ArgId) -> bool {
    match condition {
        rules::Condition::ArgAmount(id, _)
        | rules::Condition::ArgAtLeastRemainingToughness(id)
        | rules::Condition::Count(id, _) => *id == amount,
        rules::Condition::Of(_, inner)
        | rules::Condition::Not(inner)
        | rules::Condition::Each(_, inner)
        | rules::Condition::AnyPlayer(_, inner) => condition_refers_to_amount(inner, amount),
        rules::Condition::All(inner) | rules::Condition::Any(inner) => {
            inner.iter().any(|condition| condition_refers_to_amount(condition, amount))
        }
        _ => false,
    }
}

fn then_refers_to_amount(then: &rules::Then, amount: rules::ArgId) -> bool {
    match then {
        rules::Then::Effects(effects) => effects.iter().any(|effect| {
            std::iter::once(&effect.kind)
                .chain(effect.follow_ups.iter().flatten())
                .any(|kind| effect_kind_refers_to_amount(kind, amount))
        }),
    }
}

fn effect_kind_refers_to_amount(
    kind: &vocabulary::terms::EffectKind,
    amount: rules::ArgId,
) -> bool {
    matches!(
        kind,
        vocabulary::terms::EffectKind::Draw(rules::Amount::FromArg(id))
            | vocabulary::terms::EffectKind::LoseLife(rules::Amount::FromArg(id))
            | vocabulary::terms::EffectKind::Discard(rules::Amount::FromArg(id))
            | vocabulary::terms::EffectKind::GainLife(rules::Amount::FromArg(id))
            | vocabulary::terms::EffectKind::Mill(rules::Amount::FromArg(id))
            | vocabulary::terms::EffectKind::PutCounters {
                amount: rules::Amount::FromArg(id),
                ..
            }
            | vocabulary::terms::EffectKind::Damage(rules::Amount::FromArg(id))
            if *id == amount
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReplacementStep {
    SelfReplacement,
    Control,
    Copy,
    BackFaceUp,
    Any,
}

impl ReplacementStep {
    const IN_ORDER: [Self; 5] = [
        Self::SelfReplacement,
        Self::Control,
        Self::Copy,
        Self::BackFaceUp,
        Self::Any,
    ];

    const fn of(outcome: &rules::ReplacementOutcome) -> Self {
        match outcome {
            rules::ReplacementOutcome::Replaced(_)
            | rules::ReplacementOutcome::Modified(_)
            | rules::ReplacementOutcome::Prevented(_) => Self::Any,
        }
    }
}

fn choose<E: Event>(
    answers: &rules::Rules,
    event: &E,
    applied: &[rules::ReplacementInstance],
    choices_to_ask: &mut Vec<rules::PendingReplacement<E>>,
    asked: &mut bool,
    instruction_only: bool,
) -> Option<(rules::ReplacementInstance, rules::ReplacementOutcome)> {
    let options: Vec<_> = answers
        .replacements(event)
        .into_iter()
        .filter(|(instance, _)| !applied.contains(instance))
        .filter(|(instance, _)| {
            !instruction_only
                || change_refers_to_amount(&instance.change.change, events::Draw::AMOUNT)
        })
        .flat_map(|(instance, outcome)| match outcome {
            rules::ReplacementOutcome::Modified(
                vocabulary::terms::EnteringModification::Optional {
                    modification,
                    otherwise,
                },
            ) => vec![
                (
                    instance.clone(),
                    rules::ReplacementOutcome::Modified(*modification),
                ),
                (
                    instance,
                    rules::ReplacementOutcome::Modified(
                        vocabulary::terms::EnteringModification::Declined(otherwise),
                    ),
                ),
            ],
            other => vec![(instance, other)],
        })
        .collect();
    let step = ReplacementStep::IN_ORDER
        .into_iter()
        .find(|step| options.iter().any(|(_, outcome)| ReplacementStep::of(outcome) == *step))
        .unwrap_or(ReplacementStep::Any);
    bevy::log::trace!(
        target: "verdigris::616.1",
        ?step,
        options = options.len(),
        "replacement step"
    );
    let options: Vec<_> =
        options.into_iter().filter(|(_, outcome)| ReplacementStep::of(outcome) == step).collect();
    match options.len() {
        0 => None,
        1 => options.into_iter().next(),
        _ => {
            let Some(player) = answers.affected_player(event) else {
                return options.into_iter().next();
            };
            let choice = actions::Choice::Replacement(actions::ReplacementChoice {
                player,
                options: options.iter().map(|(_, outcome)| outcome.clone()).collect(),
            });
            choices_to_ask.push(rules::PendingReplacement {
                choice: Some(choice),
                event: Some(event.clone()),
                options,
                applied: applied.to_vec(),
            });
            *asked = true;
            None
        }
    }
}

fn apply_outcome<E: Event>(
    (instance, outcome): (rules::ReplacementInstance, rules::ReplacementOutcome),
    event: &E,
    mut applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    performed: &mut StateBasedActionsPerformed,
) {
    match outcome {
        rules::ReplacementOutcome::Replaced(then) => {
            applied.push(instance);
            then.announce_with_applied(event, answers_rules, commands, asks, performed, &applied);
        }
        rules::ReplacementOutcome::Modified(modification) => {
            let modified = event.modified(&modification);
            bevy::log::trace!(
                target: "verdigris::614.1c",
                ?instance,
                ?modification,
                is_modified = modified.is_some(),
                "modify"
            );
            applied.push(instance);
            commands.write_message(rules::ReplacedAttempt {
                event: modified.unwrap_or_else(|| event.clone()),
                applied,
            });
        }
        rules::ReplacementOutcome::Prevented(prevented) => {
            let before = E::args().iter().find_map(|id| match event.arg(*id) {
                Some(vocabulary::logic::ArgValue::Amount(amount)) => Some(amount),
                _ => None,
            });
            let Some(modified) = event.prevented(prevented) else {
                bevy::log::trace!(
                    target: "verdigris::615.6",
                    ?instance,
                    ?before,
                    "prevention does not apply; the event is re-announced unchanged"
                );
                applied.push(instance);
                commands.write_message(rules::ReplacedAttempt {
                    event: event.clone(),
                    applied,
                });
                return;
            };
            let after = E::args().iter().find_map(|id| match modified.arg(*id) {
                Some(vocabulary::logic::ArgValue::Amount(amount)) => Some(amount),
                _ => None,
            });
            let fully_prevented = after == Some(0);
            bevy::log::trace!(
                target: "verdigris::615.6",
                ?instance,
                prevented,
                ?before,
                ?after,
                fully_prevented,
                "prevention applied"
            );
            applied.push(instance);
            if fully_prevented {
                return;
            }
            commands.write_message(rules::ReplacedAttempt {
                event: modified,
                applied,
            });
        }
    }
}

fn apply_answers<E: Event>(
    mut answers: MessageReader<actions::Answered>,
    pending: &mut Vec<rules::PendingReplacement<E>>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    performed: &mut StateBasedActionsPerformed,
) {
    for answered in answers.read() {
        let actions::Action::ChooseReplacement(index) = &answered.answer else {
            continue;
        };
        let Some(pending_index) =
            pending.iter().position(|entry| entry.choice.as_ref() == Some(&answered.choice))
        else {
            continue;
        };
        let answered_entry = pending.remove(pending_index);
        let Some(outcome) = answered_entry.options.into_iter().nth(*index) else {
            continue;
        };
        let Some(event) = answered_entry.event else {
            continue;
        };
        apply_outcome(
            outcome,
            &event,
            answered_entry.applied,
            answers_rules,
            commands,
            asks,
            performed,
        );
    }
}

/// 614.1a Effects that use the word “instead” are replacement effects. Most replacement effects use
/// the word “instead” to indicate what events will be replaced with other events.
///
/// 614.5. A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to
/// affect an event or any modified events that may replace that event.
///
/// 616.1. If two or more replacement and/or prevention effects are attempting to modify the way an
/// event affects an object or player, the affected object’s controller (or its owner if it has no
/// controller) or the affected player chooses one to apply, following the steps listed below. If
/// two or more players have to make these choices at the same time, choices are made in APNAP order
/// (see rule 101.4).
///
/// # See also
///
/// 614.1c Effects that read “[This permanent] enters with . . . ,” “As [this permanent] enters . .
/// . ,” or “[This permanent] enters as . . . “ are replacement effects.
///
/// 614.1d Continuous effects that read “[This permanent] enters . . .” or “[Objects] enter [the
/// battlefield] . . .” are replacement effects.
///
/// 614.12. Some replacement effects modify how a permanent enters the battlefield. (See rules
/// 614.1c–d.) Such effects may come from the permanent itself if they affect only that permanent
/// (as opposed to a general subset of permanents that includes it). They may also come from other
/// sources. To determine which replacement effects apply and how they apply, check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account
/// replacement effects that have already modified how it enters the battlefield (see rule 616.1),
/// continuous effects from the permanent’s own static abilities that would apply to it once it’s on
/// the battlefield, and continuous effects that already exist and would apply to the permanent.
///
/// 615.1. Some continuous effects are prevention effects. Like replacement effects (see rule 614),
/// prevention effects apply continuously as events happen—they aren’t locked in ahead of time.
/// Such effects watch for a damage event that would happen and completely or partially prevent the
/// damage that would be dealt. They act like “shields” around whatever they’re affecting.
///
/// 615.6. If damage that would be dealt is prevented, it never happens. A modified event may occur
/// instead, which may in turn trigger abilities. Note that the modified event may contain
/// instructions that can’t be carried out, in which case the impossible instruction is simply
/// ignored.
///
/// # Notes
///
/// 614.12a: an optional entering modification (riot 702.136a, unleash 702.98a) is asked as the
/// ordinary replacement choice; the pipeline materializes its two branches so `ChooseReplacement`
/// answers it, and 616.1e/616.1f order the rest.
///
/// With several applicable `Instead` effects, the affected object’s controller or affected player
/// chooses one; the chosen `Then` reaches the performer through the same pipeline as a single
/// replacement. 614.5’s “gets only one opportunity to affect an event or any modified events that
/// may replace that event” compares effect instances; a declined optional replacement still drops
/// the set; and only
/// `Draw`, `Mill`, `Create`, `Counter`, `DealDamage`, `LoseLife` and `GainLife` carry it on
/// `ReplacedAttempt`.
///
/// A `Modify` outcome keeps the event (614.1c): the modified event re-enters the pipeline, and when
/// it has no modified form the unchanged event does, with the instance in the applied set. 616.1f:
/// "this process is repeated (taking into account only replacement or prevention effects that would
/// now be applicable)".
///
/// 615.1/615.6: prevention is a `Prevented` outcome in the same 616.1 `Any` bucket as `Instead` and
/// `Modify`; it reduces `DealDamage.amount` (120.4b) before `Resolve`, so 120.3a/e/f and lifelink
/// observe the post-prevention amount. A fully prevented event is consumed with no `Resolve`/`Did`.
/// The prevention amount is resolved with the same `608.2h` resolver effects use (absorb's fixed
/// `KeywordAmount` needs no game lookup). No system in this crate requires every
/// `Attempt<DealDamage>` to reach `Resolve`: only `r510_1`/`r510_2` write those attempts, and
/// `count_announced_events` counts them without pairing them to resolves.
///
/// 702.64c "If an object has multiple instances of absorb, each applies separately" is only partly
/// modelled: two *identical* instances on one creature have the same source and change, so the
/// collector's per-source `used` set and 614.5's applied set both drop the second one. Different
/// instances (different amounts) still apply in turn under 616.1f. 615.2/609.7's "any source"
/// filter is `Condition::True` (`any_source()`), so a prevention can name a spell or player source
/// too; the holder is the damage recipient, the affected object of 616.1.
///
/// 616.1's steps: only 616.1e is modelled, so any applicable effect may be chosen. 616.1a "If any
/// of the replacement and/or prevention effects are self-replacement effects (see rule 614.15),
/// one of them must be chosen" is not modelled: `Then` carries no self-replacement marker. 616.1b
/// "If any ... would modify under whose control an object would enter the battlefield, one of
/// them must be chosen" is deferred with 110.2a (`MoveToZone` has no control-changing field).
/// 616.1c "... would cause an object to become a copy of another object as it enters the
/// battlefield ..." is not modelled (no copy system). 616.1d "... would cause a card to enter the
/// battlefield with its back face up ..." is not modelled (no back-face system).
///
/// 614.12: filters see the entering object as it is now, not as it would exist on the battlefield
/// (`r400_6` `# Notes`), so a continuous "[Objects] enter tapped" effect is evaluated while the
/// entering object is still a spell.
///
/// 121.2a applies replacements “that refer to the number of cards drawn” to an instruction before
/// its individual draws. A change refers to the number when its condition reads `Draw::AMOUNT` or
/// its result uses `Amount::FromArg(Draw::AMOUNT)` (Test Painful Lessons does both). Only after
/// those are exhausted is a multi-card draw split, so each one-card draw takes its own
/// replacements: Thought Reflection applies once per draw (614.5), and 616.1g’s order holds
/// because the instruction-level effect is chosen before the contained per-card effects. A
/// multi-card instruction stays intact from announcement until this pipeline splits it, so a
/// number-referencing replacement can see the whole instruction.
pub fn r614_1a_r614_5_r616_1_replacement_effects<E: Event>(
    mut incoming: MessageReader<Attempt<E>>,
    mut replaced: MessageReader<rules::ReplacedAttempt<E>>,
    mut proceeds: MessageWriter<Resolve<E>>,
    mut asks: MessageWriter<May<E>>,
    mut choices: MessageWriter<actions::Ask>,
    answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    mut pending: Local<Vec<rules::PendingReplacement<E>>>,
    mut rules_and_game: ParamSet<(rules::Rules, Game)>,
) {
    let apnap_order = rules_and_game.p1().players_in_apnap_order();
    let answers_rules = rules_and_game.p0();
    let pending = &mut *pending;
    apply_answers(
        answers,
        pending,
        &answers_rules,
        &mut commands,
        &mut asks,
        &mut state_based_actions_performed,
    );
    let mut choices_to_ask: Vec<rules::PendingReplacement<E>> = Vec::new();
    let attempts = incoming
        .read()
        .map(|attempt| ((**attempt).clone(), Vec::new()))
        .chain(replaced.read().map(|attempt| (attempt.event.clone(), attempt.applied.clone())));
    for (event, applied) in attempts {
        if !rust::Evaluator::legal(&answers_rules, &event) {
            continue;
        }
        let individuals = event.individual_events();
        let instruction = individuals.len() > 1;
        let mut asked = false;
        match choose(
            &answers_rules,
            &event,
            &applied,
            &mut choices_to_ask,
            &mut asked,
            instruction,
        ) {
            Some(outcome) => {
                apply_outcome(
                    outcome,
                    &event,
                    applied,
                    &answers_rules,
                    &mut commands,
                    &mut asks,
                    &mut state_based_actions_performed,
                );
            }
            None if asked => {}
            None => {
                bevy::log::trace!(
                    target: "verdigris::616.1",
                    event = ?E::ID,
                    applied = applied.len(),
                    "no replacement applies; the event resolves"
                );
                if !instruction {
                    proceeds.write(Resolve(event));
                    continue;
                }
                for individual in individuals {
                    let mut individual_asked = false;
                    match choose(
                        &answers_rules,
                        &individual,
                        &applied,
                        &mut choices_to_ask,
                        &mut individual_asked,
                        false,
                    ) {
                        Some(outcome) => {
                            apply_outcome(
                                outcome,
                                &individual,
                                applied.clone(),
                                &answers_rules,
                                &mut commands,
                                &mut asks,
                                &mut state_based_actions_performed,
                            );
                        }
                        None if individual_asked => {}
                        None => {
                            proceeds.write(Resolve(individual));
                        }
                    }
                }
            }
        }
    }
    choices_to_ask.sort_by_key(|entry| {
        let Some(actions::Choice::Replacement(replacement)) = entry.choice.as_ref() else {
            return usize::MAX;
        };
        apnap_order
            .iter()
            .position(|player| *player == replacement.player)
            .unwrap_or(apnap_order.len())
    });
    for entry in choices_to_ask {
        let Some(choice) = entry.choice.clone() else {
            continue;
        };
        choices.write(actions::Ask(choice));
        pending.push(entry);
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::LIBRARY;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn opponent_cannot_win_while_platinum_angel_is_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([FELIDAR_SOVEREIGN]).life(40),
            P2.battlefield([PLATINUM_ANGEL]),
        ]);
        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert!(!game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn drawing_from_an_empty_library_with_laboratory_maniac_wins_the_game_instead() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([LABORATORY_MANIAC])
                .empty_library()
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        assert!(game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn platinum_angel_stops_the_laboratory_maniac_win_without_losing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([LABORATORY_MANIAC])
                .empty_library()
                .mana_pool(mana![2, U]),
            P2.battlefield([PLATINUM_ANGEL]),
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        assert!(!game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn entering_replacements_ask_the_entering_objects_controller() -> TestResult {
        use crate::{BATTLEFIELD, PLUS_ONE_PLUS_ONE, counters};
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([IMPOSING_SOVEREIGN]),
                P2.active().hand([SPIKE_FEEDER]).mana_pool(mana![1, G, G]),
            ]);
        let [spike_feeder] = game.player(p2).cards_in(HAND).exactly::<1>(SPIKE_FEEDER)?;
        game.play([p2.cast(spike_feeder).pass_priority(), p1.pass_priority()])?;

        let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P2 to choose which entering replacement applies");
        };
        assert_eq!(choice.player, p2.id);
        assert_eq!(choice.options.len(), 2);

        game.play([p2.choose_replacement(0)])?;

        let [entered] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPIKE_FEEDER)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert!(
            game.is_tapped(entered),
            "616.1f: after one is applied, the other is re-evaluated and applied"
        );
        Ok(())
    }

    #[test]
    fn riot_declined_enters_without_a_counter_and_can_attack() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::counters;

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ZHUR_TAA_GOBLIN]).mana_pool(mana![R, G]), P2]);
        let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(ZHUR_TAA_GOBLIN)?;
        game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose whether Zhur-Taa Goblin enters with a counter");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.options.len(), 2);
        game.play([p1.choose_replacement(1)])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZHUR_TAA_GOBLIN)?;
        assert_eq!(game.get::<counters::Counters>(entered), None);
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([entered]),
        ])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.is_attacking(entered));
        Ok(())
    }

    #[test]
    fn riot_counter_branch_enters_with_one_counter_and_no_haste() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ZHUR_TAA_GOBLIN]).mana_pool(mana![R, G]), P2]);
        let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(ZHUR_TAA_GOBLIN)?;
        game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose a counter for Zhur-Taa Goblin");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.options.len(), 2);
        game.play([p1.choose_replacement(0)])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZHUR_TAA_GOBLIN)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.pt(entered), Some(crate::pt!(3, 3)));
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.act(p1, actions::Action::DeclareAttackers(vec![entered.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![entered.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(entered.into()),
                    why: rules::Why::Restriction(events::attack::SUMMONING_SICK),
                }],
            })
        );
        assert!(!game.is_attacking(entered));
        Ok(())
    }

    #[test]
    fn competing_replacements_ask_the_affected_objects_controller() -> TestResult {
        use crate::{BATTLEFIELD, EXILE};
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS])
                .battlefield([LEYLINE_OF_THE_VOID])
                .hand([MURDER])
                .mana_pool(mana![1, B, B]),
            P2.battlefield([TEST_KALITAS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose which replacement applies");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.options.len(), 2);

        game.play([p1.choose_replacement(0)])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        Ok(())
    }

    #[test]
    fn two_thought_reflections_draw_four_cards_from_one_draw_step_draw() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([THOUGHT_REFLECTION, THOUGHT_REFLECTION]).library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                FOREST,
            ]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;

        let Some(actions::Choice::Replacement(_)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose which replacement applies");
        };
        game.play([p1.choose_replacement(0)])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 4);
        Ok(())
    }

    #[test]
    fn thought_reflection_replaces_each_draw_of_divination() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([THOUGHT_REFLECTION])
                .library([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER, FOREST])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        assert!(game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS));
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before - 1 + 4);
        Ok(())
    }

    #[test]
    fn two_thought_reflections_apply_to_each_draw_of_divination() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([THOUGHT_REFLECTION, THOUGHT_REFLECTION])
                .library([
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                ])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        while let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        {
            assert_eq!(choice.player, p1.id);
            game.play([p1.choose_replacement(0)])?;
        }
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before - 1 + 8);
        Ok(())
    }

    #[test]
    fn simultaneous_replacement_choices_are_asked_in_apnap_order() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::builder().turn(2, turns::Step::Untap).players([
            P1.battlefield([THOUGHT_REFLECTION, THOUGHT_REFLECTION]),
            P2.active().battlefield([MASTER_OF_THE_FEAST]),
            P3.battlefield([THOUGHT_REFLECTION, THOUGHT_REFLECTION]),
        ]);
        let p1_hand_before = game.player(p1).cards_in(HAND).count();
        let p3_hand_before = game.player(p3).cards_in(HAND).count();

        game.play([
            p2.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
            p1.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(first)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P3 to choose first in APNAP order from P2");
        };
        assert_eq!(first.player, p3.id);

        game.play([p3.choose_replacement(0)])?;

        let Some(actions::Choice::Replacement(second)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose next");
        };
        assert_eq!(second.player, p1.id);

        game.play([p1.choose_replacement(0)])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        assert_eq!(game.player(p3).cards_in(HAND).count(), p3_hand_before + 4);
        assert_eq!(game.player(p1).cards_in(HAND).count(), p1_hand_before + 4);
        Ok(())
    }
}
