use bevy::prelude::{Commands, Entity, Local, MessageReader, MessageWriter, ParamSet, Res, ResMut};
use std::collections::VecDeque;

use crate::Attempt;
use crate::Game;
use crate::LORE;
use crate::MAY;
use crate::May;
use crate::PLUS_ONE_PLUS_ONE;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;
use crate::rust;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;

const DEVOUR_PICK: vocabulary::terms::ChoiceId = vocabulary::terms::ChoiceId("702.82a/devour");
const AMPLIFY_PICK: vocabulary::terms::ChoiceId = vocabulary::terms::ChoiceId("702.38a/reveal");
const TRIBUTE_PICK: vocabulary::terms::ChoiceId = vocabulary::terms::ChoiceId("702.104a/tribute");
const DEVOUR_CAUSE: rules::EventId = rules::EventId("702.82a/devour");

fn entering_object<E: Event>(event: &E) -> Option<Entity> {
    let id = match E::HOLDER {
        rules::ArgRef::Arg(id)
        | rules::ArgRef::ControllerOf(id)
        | rules::ArgRef::OwnerOf(id)
        | rules::ArgRef::SourceOf(id)
        | rules::ArgRef::DefendingPlayerOf(id)
        | rules::ArgRef::TriggerArg(id)
        | rules::ArgRef::ControllerOfTriggerArg(id) => id,
        rules::ArgRef::Entity(entity) => return Some(entity),
        rules::ArgRef::NewObjectIn { .. }
        | rules::ArgRef::TopCardOfLibrary { .. }
        | rules::ArgRef::Created
        | rules::ArgRef::Chosen
        | rules::ArgRef::GiftRecipient
        | rules::ArgRef::ExiledByPair
        | rules::ArgRef::OtherOpponents => return None,
    };
    match event.arg(id) {
        Some(vocabulary::logic::ArgValue::Entity(entity)) => Some(entity),
        _ => None,
    }
}

const fn lore_counters(count: u32) -> Option<vocabulary::terms::CounterAmount> {
    if count == 0 {
        return None;
    }
    Some(vocabulary::terms::CounterAmount {
        count: vocabulary::terms::Amount::Fixed(count),
        kind: LORE,
    })
}

fn plus_one_counters(count: i32) -> Option<vocabulary::terms::CounterAmount> {
    if count <= 0 {
        return None;
    }
    Some(vocabulary::terms::CounterAmount {
        count: vocabulary::terms::Amount::Fixed(u32::try_from(count).ok()?),
        kind: PLUS_ONE_PLUS_ONE,
    })
}

fn finish_entering<E: Event>(
    pending: rules::PendingEntering<E>,
    counters: Option<vocabulary::terms::CounterAmount>,
    designation: Option<vocabulary::terms::Designation>,
    commands: &mut Commands,
) {
    bevy::log::trace!(
        target: "verdigris::614.12a",
        ?counters,
        ?designation,
        "entering choice applied"
    );
    let mut modified_event = pending.event.clone();
    if let Some(amount) = counters {
        modified_event = modified_event
            .modified(&vocabulary::terms::EnteringModification::EntersWithCounters(amount))
            .unwrap_or(modified_event);
    }
    if let Some(designation) = designation {
        let effect = vocabulary::card_text::becomes(designation)
            .object_from(vocabulary::events::MoveToZoneRoles);
        modified_event = modified_event
            .modified(&vocabulary::terms::EnteringModification::Declined(Some(
                Box::new(effect),
            )))
            .unwrap_or(modified_event);
    }
    let mut applied = pending.applied;
    applied.push(pending.instance);
    commands.write_message(rules::ReplacedAttempt {
        event: modified_event,
        applied,
    });
}

fn fixed_entering_candidates(
    answers_rules: &rules::Rules,
    zone: vocabulary::terms::ZoneName,
    controller: players::PlayerId,
    exclude: Entity,
    matches: impl Fn(Entity, &cards::Characteristics) -> bool,
) -> std::collections::BTreeSet<Entity> {
    let mut candidates = std::collections::BTreeSet::new();
    for entity in answers_rules.entities.iter() {
        let id = entity.id();
        if id == exclude {
            continue;
        }
        let Some(in_zone) = entity.get::<zones::InZone>() else {
            continue;
        };
        let Ok((_, name, _)) = answers_rules.zones.get(**in_zone) else {
            continue;
        };
        if *name != zone {
            continue;
        }
        let belongs = if zone == vocabulary::terms::ZoneName::Battlefield {
            entity.get::<cards::Controller>().is_some_and(|found| **found == controller)
        } else {
            entity.get::<cards::Owner>().is_some_and(|found| **found == controller)
        };
        if !belongs {
            continue;
        }
        let characteristics = answers_rules.characteristics(id, false);
        if matches(id, &characteristics) {
            candidates.insert(id);
        }
    }
    candidates
}

const fn entering_pick_id(
    modification: &vocabulary::terms::EnteringModification,
) -> Option<vocabulary::terms::ChoiceId> {
    match modification {
        vocabulary::terms::EnteringModification::Devour { .. } => Some(DEVOUR_PICK),
        vocabulary::terms::EnteringModification::Reveal { .. } => Some(AMPLIFY_PICK),
        vocabulary::terms::EnteringModification::Tribute { .. } => Some(TRIBUTE_PICK),
        _ => None,
    }
}

fn entering_already_asked<E: Event>(
    entering: &[rules::PendingEntering<E>],
    pick_id: vocabulary::terms::ChoiceId,
    object: Entity,
) -> bool {
    entering.iter().any(|pending| {
        matches!(&pending.choice, actions::Choice::Pick(asked) if asked.id == pick_id)
            && entering_object(&pending.event) == Some(object)
    })
}

fn ask_read_ahead_choice<E: Event>(
    instance: rules::ReplacementInstance,
    modification: vocabulary::terms::EnteringModification,
    event: &E,
    applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    entering: &mut Vec<rules::PendingEntering<E>>,
    controller: players::PlayerId,
    object: Entity,
) {
    let already_asked = entering.iter().any(|pending| {
        matches!(&pending.choice, actions::Choice::Modes(asked) if asked.source == object)
    });
    if already_asked {
        return;
    }
    let final_chapter = answers_rules
        .characteristics(object, false)
        .triggered_abilities
        .iter()
        .filter_map(vocabulary::terms::TriggeredAbility::chapter_number)
        .max()
        .unwrap_or(0);
    if final_chapter == 0 {
        finish_entering(
            rules::PendingEntering {
                choice: actions::Choice::Modes(actions::ModeChoice {
                    player: controller,
                    source: object,
                    legal: std::collections::BTreeSet::new(),
                    total: 0,
                    count: actions::Count::exactly(1),
                }),
                event: (*event).clone(),
                applied,
                instance,
                modification,
            },
            None,
            None,
            commands,
        );
        return;
    }
    let choice = actions::Choice::Modes(actions::ModeChoice {
        player: controller,
        source: object,
        legal: (0..usize::try_from(final_chapter).unwrap_or(usize::MAX)).collect(),
        total: usize::try_from(final_chapter).unwrap_or(usize::MAX),
        count: actions::Count::exactly(1),
    });
    bevy::log::trace!(
        target: "verdigris::614.12a",
        final_chapter,
        player = ?controller,
        "ask read ahead entering choice"
    );
    commands.write_message(actions::Ask(choice.clone()));
    entering.push(rules::PendingEntering {
        choice,
        event: (*event).clone(),
        applied,
        instance,
        modification,
    });
}

fn devour_creature_candidates(
    answers_rules: &rules::Rules,
    controller: players::PlayerId,
    object: Entity,
) -> actions::Candidates {
    let candidates = fixed_entering_candidates(
        answers_rules,
        vocabulary::terms::ZoneName::Battlefield,
        controller,
        object,
        |_, characteristics| characteristics.types.contains(&vocabulary::terms::CardType::Creature),
    );
    actions::Candidates::Fixed(candidates)
}

fn amplify_candidates(
    answers_rules: &rules::Rules,
    controller: players::PlayerId,
    object: Entity,
) -> actions::Candidates {
    let subtypes: Vec<_> =
        answers_rules.characteristics(object, false).subtypes.iter_known().collect();
    let candidates = fixed_entering_candidates(
        answers_rules,
        vocabulary::terms::ZoneName::Hand,
        controller,
        object,
        |_, characteristics| {
            subtypes.iter().any(|subtype| characteristics.subtypes.contains(*subtype))
        },
    );
    actions::Candidates::Fixed(candidates)
}

fn ask_entering_choice<E: Event>(
    instance: rules::ReplacementInstance,
    modification: vocabulary::terms::EnteringModification,
    event: &E,
    applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    entering: &mut Vec<rules::PendingEntering<E>>,
) {
    let Some(controller) = answers_rules.affected_player(event) else {
        return;
    };
    let Some(object) = entering_object(event) else {
        return;
    };
    let context = events::AbilityContext {
        spell_or_ability: *controller,
    };
    if matches!(
        modification,
        vocabulary::terms::EnteringModification::ReadAhead
    ) {
        ask_read_ahead_choice(
            instance,
            modification,
            event,
            applied,
            answers_rules,
            commands,
            entering,
            controller,
            object,
        );
        return;
    }
    let Some(pick_id) = entering_pick_id(&modification) else {
        return;
    };
    if entering_already_asked(entering, pick_id, object) {
        return;
    }
    let (id, among, count) = match &modification {
        vocabulary::terms::EnteringModification::Devour { quality, .. }
            if **quality == effects::creature() =>
        {
            (
                DEVOUR_PICK,
                devour_creature_candidates(answers_rules, controller, object),
                actions::Count::up_to(u32::MAX),
            )
        }
        vocabulary::terms::EnteringModification::Devour { quality, .. } => (
            DEVOUR_PICK,
            actions::Candidates::Matching {
                filter: (**quality).clone() & effects::controlled_by(rules::You),
                context,
                check: actions::CandidateCheck::Sacrifice {
                    cause: DEVOUR_CAUSE,
                },
            },
            actions::Count::up_to(u32::MAX),
        ),
        vocabulary::terms::EnteringModification::Reveal { .. } => (
            AMPLIFY_PICK,
            amplify_candidates(answers_rules, controller, object),
            actions::Count::up_to(u32::MAX),
        ),
        vocabulary::terms::EnteringModification::Tribute { .. } => (
            TRIBUTE_PICK,
            actions::Candidates::Matching {
                filter: effects::Filter::player()
                    & effects::controlled_by(vocabulary::logic::Players::Opponents),
                context,
                check: actions::CandidateCheck::None,
            },
            actions::Count::exactly(1),
        ),
        _ => return,
    };
    let choice = actions::Choice::Pick(actions::PickChoice {
        id,
        player: controller,
        source: Some(object),
        among,
        count,
        ordered: false,
    });
    bevy::log::trace!(
        target: "verdigris::614.12a",
        ?modification,
        player = ?controller,
        "ask entering choice"
    );
    commands.write_message(actions::Ask(choice.clone()));
    entering.push(rules::PendingEntering {
        choice,
        event: event.clone(),
        applied,
        instance,
        modification,
    });
}

fn apply_read_ahead_answer<E: Event>(
    answered: &actions::Answered,
    entering: &mut Vec<rules::PendingEntering<E>>,
    commands: &mut Commands,
) -> bool {
    let actions::Choice::Modes(asked) = &answered.choice else {
        return false;
    };
    let Some(index) = entering.iter().position(|pending| {
        matches!(&pending.choice, actions::Choice::Modes(pending_asked)
            if pending_asked.player == asked.player && pending_asked.source == asked.source)
    }) else {
        return true;
    };
    let actions::Action::ChooseModes(modes) = &answered.answer else {
        return true;
    };
    let Some(&mode) = modes.first() else {
        return true;
    };
    let pending = entering.remove(index);
    finish_entering(
        pending,
        lore_counters(u32::try_from(mode.saturating_add(1)).unwrap_or(u32::MAX)),
        None,
        commands,
    );
    true
}

fn apply_entering_answers<E: Event>(
    answers: &[actions::Answered],
    entering: &mut Vec<rules::PendingEntering<E>>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
) {
    for answered in answers {
        if apply_read_ahead_answer(answered, entering, commands) {
            continue;
        }
        let Some(index) = entering.iter().position(|pending| {
            let (actions::Choice::Pick(asked), actions::Choice::Pick(answered_pick)) =
                (&pending.choice, &answered.choice)
            else {
                return false;
            };
            asked.id == answered_pick.id
                && asked.player == answered_pick.player
                && (answered_pick.source.is_none() || asked.source == answered_pick.source)
        }) else {
            continue;
        };
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let pending = entering.remove(index);
        match &pending.modification.clone() {
            vocabulary::terms::EnteringModification::Devour { per, .. } => {
                let controller = answers_rules.affected_player(&pending.event);
                let object = entering_object(&pending.event);
                if let (Some(player), Some(source)) = (controller, object) {
                    for &permanent in chosen {
                        commands.write_message(Attempt(events::Sacrifice {
                            permanent,
                            cause: DEVOUR_CAUSE,
                            player,
                            source,
                        }));
                    }
                }
                let count = (*per).saturating_mul(i32::try_from(chosen.len()).unwrap_or(i32::MAX));
                let designation = (!chosen.is_empty())
                    .then_some(vocabulary::keywords::r702_82a_r702_82b_r702_82c_devour::DEVOURED);
                finish_entering(pending, plus_one_counters(count), designation, commands);
            }
            vocabulary::terms::EnteringModification::Reveal { then, .. } => {
                let revealed = u32::try_from(chosen.len()).unwrap_or(u32::MAX);
                finish_entering(pending, revealed_counters(then, revealed), None, commands);
            }
            vocabulary::terms::EnteringModification::Tribute { amount } => {
                let is_opponent_choice = matches!(
                    &pending.choice,
                    actions::Choice::Pick(choice) if choice.id == TRIBUTE_PICK
                );
                if is_opponent_choice {
                    let Some(&opponent) = chosen.first() else {
                        continue;
                    };
                    let Some(object) = entering_object(&pending.event) else {
                        continue;
                    };
                    let may = actions::Choice::Pick(actions::PickChoice {
                        id: MAY,
                        player: players::PlayerId(opponent),
                        source: Some(object),
                        among: actions::Candidates::Fixed(std::collections::BTreeSet::from([
                            object,
                        ])),
                        count: actions::Count::up_to(1),
                        ordered: false,
                    });
                    bevy::log::trace!(
                        target: "verdigris::614.12a",
                        opponent = ?opponent,
                        "ask tribute counters"
                    );
                    commands.write_message(actions::Ask(may.clone()));
                    entering.push(rules::PendingEntering {
                        choice: may,
                        ..pending
                    });
                } else {
                    let paid = !chosen.is_empty();
                    let designation = paid
                        .then_some(vocabulary::keywords::r702_104a_r702_104b_tribute::TRIBUTE_PAID);
                    finish_entering(
                        pending,
                        paid.then(|| plus_one_counters(**amount)).flatten(),
                        designation,
                        commands,
                    );
                }
            }
            _ => {}
        }
    }
}

fn revealed_counters(
    then: &vocabulary::terms::EnteringModification,
    revealed: u32,
) -> Option<vocabulary::terms::CounterAmount> {
    let vocabulary::terms::EnteringModification::EntersWithCounters(amount) = then else {
        return None;
    };
    let count = revealed_amount(&amount.count, revealed);
    (!matches!(count, vocabulary::terms::Amount::Fixed(0))).then_some(
        vocabulary::terms::CounterAmount {
            count,
            kind: amount.kind,
        },
    )
}

fn revealed_amount(amount: &vocabulary::terms::Amount, revealed: u32) -> vocabulary::terms::Amount {
    match amount {
        vocabulary::terms::Amount::RevealedCount => vocabulary::terms::Amount::Fixed(revealed),
        vocabulary::terms::Amount::Times(factor, inner) => match revealed_amount(inner, revealed) {
            vocabulary::terms::Amount::Fixed(count) => vocabulary::terms::Amount::Fixed(
                u32::try_from(**factor).unwrap_or_default().saturating_mul(count),
            ),
            other => vocabulary::terms::Amount::Times(*factor, Box::new(other)),
        },
        other => other.clone(),
    }
}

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
    Compleated,
}

impl ReplacementStep {
    const IN_ORDER: [Self; 6] = [
        Self::SelfReplacement,
        Self::Control,
        Self::Copy,
        Self::BackFaceUp,
        Self::Any,
        Self::Compleated,
    ];

    const fn of(outcome: &rules::ReplacementOutcome) -> Self {
        match outcome {
            rules::ReplacementOutcome::Modified(
                vocabulary::terms::EnteringModification::EntersFace(vocabulary::terms::Face::Back),
            ) => Self::BackFaceUp,
            rules::ReplacementOutcome::Modified(
                vocabulary::terms::EnteringModification::Compleated,
            ) => Self::Compleated,
            rules::ReplacementOutcome::Replaced(_)
            | rules::ReplacementOutcome::Modified(_)
            | rules::ReplacementOutcome::Prevented(_)
            | rules::ReplacementOutcome::Declined => Self::Any,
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
    let mut unused_applied = applied.to_vec();
    let options: Vec<_> = answers
        .replacements(event)
        .into_iter()
        .filter(|(instance, _)| {
            unused_applied.iter().position(|done| done == instance).is_none_or(|index| {
                unused_applied.swap_remove(index);
                false
            })
        })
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
            rules::ReplacementOutcome::Replaced(then) => match then.clone().split_may() {
                Some((accepted, declined)) => {
                    let declined = match declined {
                        rules::Then::Effects(effects) if effects.is_empty() => {
                            rules::ReplacementOutcome::Declined
                        }
                        other @ rules::Then::Effects(_) => {
                            rules::ReplacementOutcome::Replaced(other)
                        }
                    };
                    vec![
                        (
                            instance.clone(),
                            rules::ReplacementOutcome::Replaced(accepted),
                        ),
                        (instance, declined),
                    ]
                }
                None => vec![(instance, rules::ReplacementOutcome::Replaced(then))],
            },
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
                remaining: Vec::new(),
            });
            *asked = true;
            None
        }
    }
}

fn resolve_colors_spent<E: Event>(
    modification: vocabulary::terms::EnteringModification,
    event: &E,
    answers_rules: &rules::Rules,
) -> vocabulary::terms::EnteringModification {
    match modification {
        vocabulary::terms::EnteringModification::EntersWithCounters(amount)
            if matches!(amount.count, vocabulary::terms::Amount::ColorsOfManaSpent) =>
        {
            let count = entering_object(event)
                .and_then(|found| answers_rules.entities.get(found).ok())
                .and_then(|entity| entity.get::<stack::ColorsOfManaSpent>().copied())
                .map_or(0, stack::ColorsOfManaSpent::count);
            bevy::log::trace!(
                target: "verdigris::702.44a",
                count,
                "sunburst: a counter for each color of mana spent"
            );
            vocabulary::terms::EnteringModification::EntersWithCounters(
                vocabulary::terms::CounterAmount {
                    count: vocabulary::terms::Amount::Fixed(count),
                    kind: amount.kind,
                },
            )
        }
        other => other,
    }
}

fn apply_ravenous<E: Event>(
    instance: rules::ReplacementInstance,
    event: &E,
    mut applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
) {
    let object = entering_object(event);
    let count = object
        .and_then(|found| answers_rules.entities.get(found).ok())
        .and_then(|entity| entity.get::<stack::ChosenX>().copied())
        .map_or(0, |chosen| *chosen);
    let counters = (count > 0).then_some(vocabulary::terms::CounterAmount {
        count: vocabulary::terms::Amount::Fixed(count),
        kind: PLUS_ONE_PLUS_ONE,
    });
    bevy::log::trace!(
        target: "verdigris::702.156a",
        ?object,
        ?counters,
        "ravenous: enters with the announced value of X +1/+1 counters on it"
    );
    applied.push(instance);
    let modified_event = counters.map_or_else(
        || event.clone(),
        |amount| {
            event
                .modified(&vocabulary::terms::EnteringModification::EntersWithCounters(amount))
                .unwrap_or_else(|| event.clone())
        },
    );
    commands.write_message(rules::ReplacedAttempt {
        event: modified_event,
        applied,
    });
}

fn apply_compleated<E: Event>(
    instance: rules::ReplacementInstance,
    event: &E,
    mut applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
) {
    let object = entering_object(event);
    let paid = object
        .and_then(|found| answers_rules.entities.get(found).ok())
        .and_then(|entity| entity.get::<stack::PhyrexianLifePaid>().copied())
        .map_or(0, |recorded| *recorded);
    let counters = event.entering_counters();
    let mut loyalty = 0u32;
    let mut all_fixed = true;
    for amount in &counters {
        if amount.kind == vocabulary::LOYALTY {
            match amount.count {
                vocabulary::terms::Amount::Fixed(count) => {
                    loyalty = loyalty.saturating_add(count);
                }
                _ => all_fixed = false,
            }
        }
    }
    bevy::log::trace!(
        target: "verdigris::702.150a",
        ?object,
        paid,
        loyalty,
        "compleated: two loyalty counters come off for each Phyrexian mana symbol paid with life"
    );
    applied.push(instance);
    let modified_event = if paid == 0 || loyalty == 0 || !all_fixed {
        event.clone()
    } else {
        let adjusted = loyalty.saturating_sub(paid.saturating_mul(2));
        let mut kept: Vec<vocabulary::terms::CounterAmount> =
            counters.iter().filter(|amount| amount.kind != vocabulary::LOYALTY).cloned().collect();
        if adjusted > 0 {
            kept.push(vocabulary::terms::CounterAmount {
                count: vocabulary::terms::Amount::Fixed(adjusted),
                kind: vocabulary::LOYALTY,
            });
        }
        event.with_entering_counters(kept).unwrap_or_else(|| event.clone())
    };
    commands.write_message(rules::ReplacedAttempt {
        event: modified_event,
        applied,
    });
}

fn apply_enters_with_counters<E: Event>(
    modification: &vocabulary::terms::EnteringModification,
    instance: rules::ReplacementInstance,
    event: &E,
    applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
) {
    match modification {
        vocabulary::terms::EnteringModification::Ravenous => {
            apply_ravenous(instance, event, applied, answers_rules, commands);
        }
        _ => {
            apply_compleated(instance, event, applied, answers_rules, commands);
        }
    }
}

fn apply_modified<E: Event>(
    modification: vocabulary::terms::EnteringModification,
    instance: rules::ReplacementInstance,
    event: &E,
    mut applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    entering: &mut Vec<rules::PendingEntering<E>>,
) {
    if matches!(
        modification,
        vocabulary::terms::EnteringModification::Ravenous
            | vocabulary::terms::EnteringModification::Compleated
    ) {
        apply_enters_with_counters(
            &modification,
            instance,
            event,
            applied,
            answers_rules,
            commands,
        );
        return;
    }
    if matches!(
        modification,
        vocabulary::terms::EnteringModification::Devour { .. }
            | vocabulary::terms::EnteringModification::Reveal { .. }
            | vocabulary::terms::EnteringModification::ReadAhead
            | vocabulary::terms::EnteringModification::Tribute { .. }
    ) {
        ask_entering_choice(
            instance,
            modification,
            event,
            applied,
            answers_rules,
            commands,
            entering,
        );
        return;
    }
    let modification = resolve_colors_spent(modification, event, answers_rules);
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

fn apply_outcome<E: Event>(
    (instance, outcome): (rules::ReplacementInstance, rules::ReplacementOutcome),
    event: &E,
    mut applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    performed: &mut StateBasedActionsPerformed,
    entering: &mut Vec<rules::PendingEntering<E>>,
) {
    match outcome {
        rules::ReplacementOutcome::Replaced(then) => {
            applied.push(instance);
            then.announce_with_applied(event, answers_rules, commands, asks, performed, &applied);
        }
        rules::ReplacementOutcome::Modified(modification) => {
            apply_modified(
                modification,
                instance,
                event,
                applied,
                answers_rules,
                commands,
                entering,
            );
        }
        rules::ReplacementOutcome::Declined => {
            applied.push(instance);
            commands.write_message(rules::ReplacedAttempt {
                event: event.clone(),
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

fn discard_players_who_left<E: Event>(
    state: &mut rules::ReplacementState<E>,
    answers: &rules::Rules,
    left: &[players::PlayerId],
) {
    let pending_before = state.pending.len();
    let delayed_before = state.delayed.len();
    state.pending.retain(|entry| {
        entry.choice.as_ref().is_none_or(|choice| !left.contains(&choice.player()))
    });
    state.delayed.retain(|(event, _)| {
        answers.affected_player(event).is_none_or(|player| !left.contains(&player))
    });
    if state.pending.len() != pending_before || state.delayed.len() != delayed_before {
        bevy::log::trace!(
            target: "verdigris::616.1",
            event = ?E::ID,
            pending_before,
            pending_after = state.pending.len(),
            delayed_before,
            delayed_after = state.delayed.len(),
            "pending replacements of a player who left are discarded with their draws"
        );
    }
}

fn queue_before_remaining<E: Event>(
    delayed: &mut std::collections::VecDeque<(E, Vec<rules::ReplacementInstance>)>,
    held_attempts: Vec<(E, Vec<rules::ReplacementInstance>)>,
) {
    for attempt in held_attempts.into_iter().rev() {
        delayed.push_front(attempt);
    }
}

fn mature_delayed<E: Event>(
    delayed: &mut VecDeque<(E, Vec<rules::ReplacementInstance>)>,
    answers: &rules::Rules,
    queue_empty: bool,
) -> Vec<(E, Vec<rules::ReplacementInstance>)> {
    let mut matured = Vec::new();
    if !queue_empty {
        return matured;
    }
    let Some((head, _)) = delayed.front() else {
        return matured;
    };
    let head_player = answers.affected_player(head);
    while let Some((event, applied)) = delayed.pop_front() {
        if answers.affected_player(&event) != head_player {
            delayed.push_front((event, applied));
            break;
        }
        matured.push((event, applied));
    }
    matured
}

fn apply_answers<E: Event>(
    answers: &[actions::Answered],
    pending: &mut Vec<rules::PendingReplacement<E>>,
    answers_rules: &rules::Rules,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    performed: &mut StateBasedActionsPerformed,
    entering: &mut Vec<rules::PendingEntering<E>>,
    delayed: &mut VecDeque<(E, Vec<rules::ReplacementInstance>)>,
    sequence: &mut bool,
) {
    apply_entering_answers(answers, entering, answers_rules, commands);
    for answered in answers {
        let actions::Action::ChooseReplacement(index) = &answered.answer else {
            continue;
        };
        let Some(pending_index) =
            pending.iter().position(|entry| entry.choice.as_ref() == Some(&answered.choice))
        else {
            continue;
        };
        let mut answered_entry = pending.remove(pending_index);
        let Some(outcome) = answered_entry.options.into_iter().nth(*index) else {
            continue;
        };
        let Some(event) = answered_entry.event.clone() else {
            continue;
        };
        let remaining = std::mem::take(&mut answered_entry.remaining);
        let applied = answered_entry.applied.clone();
        apply_outcome(
            outcome,
            &event,
            answered_entry.applied,
            answers_rules,
            commands,
            asks,
            performed,
            entering,
        );
        bevy::log::trace!(
            target: "verdigris::616.1",
            event = ?E::ID,
            remaining = remaining.len(),
            applied = applied.len(),
            "answered replacement; remaining individual events wait for the queue to clear"
        );
        if !remaining.is_empty() {
            *sequence = true;
            for event in remaining.into_iter().rev() {
                delayed.push_front((event, applied.clone()));
            }
        }
    }
}

fn replacement_rank<E: Event>(
    entry: &rules::PendingReplacement<E>,
    apnap_order: &[players::PlayerId],
) -> usize {
    let Some(actions::Choice::Replacement(replacement)) = entry.choice.as_ref() else {
        return usize::MAX;
    };
    apnap_order.iter().position(|player| *player == replacement.player).unwrap_or(apnap_order.len())
}

fn process_attempt<E: Event>(
    event: E,
    applied: Vec<rules::ReplacementInstance>,
    answers_rules: &rules::Rules,
    proceeds: &mut MessageWriter<Resolve<E>>,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    performed: &mut StateBasedActionsPerformed,
    choices_to_ask: &mut Vec<rules::PendingReplacement<E>>,
    entering: &mut Vec<rules::PendingEntering<E>>,
) {
    if !rust::Evaluator::legal(answers_rules, &event) {
        return;
    }
    let individuals = event.individual_events();
    let instruction = individuals.len() > 1;
    let mut asked = false;
    match choose(
        answers_rules,
        &event,
        &applied,
        choices_to_ask,
        &mut asked,
        instruction,
    ) {
        Some(outcome) => {
            apply_outcome(
                outcome,
                &event,
                applied,
                answers_rules,
                commands,
                asks,
                performed,
                entering,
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
                return;
            }
            for (index, individual) in individuals.iter().enumerate() {
                let mut individual_asked = false;
                match choose(
                    answers_rules,
                    individual,
                    &applied,
                    choices_to_ask,
                    &mut individual_asked,
                    false,
                ) {
                    Some(outcome) => {
                        apply_outcome(
                            outcome,
                            individual,
                            applied.clone(),
                            answers_rules,
                            commands,
                            asks,
                            performed,
                            entering,
                        );
                    }
                    None if individual_asked => {
                        if let Some(entry) = choices_to_ask.last_mut() {
                            entry.remaining =
                                individuals.iter().skip(index.saturating_add(1)).cloned().collect();
                        }
                        bevy::log::trace!(
                            target: "verdigris::616.1",
                            event = ?E::ID,
                            index,
                            remaining = choices_to_ask.last().map_or(0, |entry| entry.remaining.len()),
                            "individual draw asked; later draws wait for the answer"
                        );
                        break;
                    }
                    None => {
                        proceeds.write(Resolve(individual.clone()));
                    }
                }
            }
        }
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
/// 616.1d: a permanent entering the battlefield with its back face up (712.14a) is the
/// `BackFaceUp` replacement step, ahead of the ordinary `Any` order.
///
/// 614.12a: an optional entering modification (riot 702.136a, unleash 702.98a) is asked as the
/// ordinary replacement choice; the pipeline materializes its two branches so `ChooseReplacement`
/// answers it, and 616.1e/616.1f order the rest.
///
/// 614.12a: a devour (702.82a/c), amplify (702.38a) or tribute (702.104a) modification asks its
/// own pick before the permanent enters - any number of permanents to sacrifice (701.21a, cause
/// 702.82a), any number of hand cards sharing a creature type with the entering object, or an
/// opponent who then decides with the shared `MAY` pick (702.104a). The move is paused in
/// `PendingEntering` until the pick is answered; only then are the sacrifices announced, the
/// counters added to the move (614.1c, 122.6a), a read ahead (702.155b) asks its controller
/// for one Modes index from 0 to its final chapter number minus one and enters with that
/// many lore counters, and, for devour/tribute, the new object marked
/// (`DEVOURED`, `TRIBUTE_PAID`) through the move's 400.7j follow-up.
///
/// 702.44a sunburst needs no pick: the pipeline reads the entering spell's
/// `stack::ColorsOfManaSpent` record (601.2h) and the printed type line of the face that
/// enters (ignoring type-changing effects, as 702.44a says), then re-announces the move
/// with that many +1/+1 or charge counters (614.1c). No record — not cast, a copy, or no
/// colored mana spent (702.44b) — re-announces the move unchanged.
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
/// 702.64c "If an object has multiple instances of absorb, each applies separately": two identical
/// instances on one creature (two Lymph Slivers) each apply, as the absorb test in `r120_3e` shows.
/// They are still asked as one choice of two equal options, which the test
/// `two_equal_absorb_instances_ask_no_question` records as a known bug. Different instances
/// (different amounts) also apply in turn under 616.1f. 615.2/609.7's "any source"
/// filter is `Condition::True` (`any_source()`), so a prevention can name a spell or player source
/// too; the holder is the damage recipient, the affected object of 616.1.
///
/// 616.1's steps: only 616.1e is modelled, so any applicable effect may be chosen, except
/// compleated (702.150a), which is taken after every other entering replacement: it takes two
/// loyalty counters off the amount the permanent would enter with, so it reads that amount
/// once 306.5b and any other enters-with replacement have set it; the 616.1 choice of order
/// against those is not asked. 616.1a "If any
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
///
/// An optional `Instead` (`then: may(..)`, 702.52a dredge) is materialized as two options
/// answered by `ChooseReplacement`, not by `May<E>`: `May<E>` for replacements is not wired
/// (`show_may`/`answer_may` are wired only for `Hooked<OpeningHandAction>`). The accepted
/// branch has the may marker cleared; the declined branch is `ReplacementOutcome::Declined`,
/// which marks the instance applied (614.5) and lets the event happen (614.6), after which
/// 616.1f offers any remaining replacements for the same event.
///
/// When one individual draw of a split instruction is asked (121.2), the later draws wait
/// in the delayed queue until every choice the replaced draw opened is answered (the ask
/// queue is empty): 121.6b “the replacement effect is completed before resuming the
/// sequence” and 614.11a “all actions required by the replacement are completed, if
/// possible, before resuming the sequence”, so a card milled by the first dredge is in
/// the graveyard when the next draw is offered its own replacements - never both from
/// the same snapshot. While the queue is non-empty the resolution is waiting
/// (`ResolutionMayState::sequence_pending`, the same state `answer_asks` reads for may
/// and payment): priority is not resumed, and 117.5 performs no state-based actions and
/// puts no triggers on the stack in between (117.5 “Each time a player would get
/// priority, the game first performs all applicable state-based actions”). Attempts are
/// taken in 121.2c order - “the active player performs all of their draws first, then
/// each other player in turn order” - and a later player’s draws wait behind an earlier
/// player’s remaining draws.
///
/// 614.11a “all actions required by the replacement are completed, if possible, before
/// resuming the sequence”: an attempt that arrives while a sequence is held (a draw the
/// replacement itself makes) is queued before the remaining draws, not behind them, so
/// the replacement’s own draw comes first; the remaining draws resume after it.
///
/// A player who leaves the game (104.3a “can concede the game at any time”, 800.4a “all
/// objects (see rule 109) owned by that player leave the game”): their open replacement choice is
/// discarded with the replacement waiting on it and their remaining draws, exactly as
/// `AskQueue::ingest` and `PendingChoice::refresh` discard a leaver’s asks and choices,
/// so a held sequence never waits on a player who is gone. Other players’ remaining
/// draws stay queued and go on.
///
/// Not modelled: 608.2n still puts the resolving spell into its owner’s graveyard when
/// its instruction begins to resolve, before a split sequence finishes; only the
/// priority, state-based-action and trigger consequences above are held. `choose`
/// auto-accepts the first option when an event has no affected player (unreachable for
/// `Draw`, which always carries `PLAYER`). A `Then` mixing may effects with a
/// `MayOrElse` effect is not split, and a may effect whose chooser is not the affected
/// player loses that chooser when the accepted branch clears the may markers.
pub fn r614_1a_r614_5_r616_1_replacement_effects<E: Event>(
    mut incoming: MessageReader<Attempt<E>>,
    mut replaced: MessageReader<rules::ReplacedAttempt<E>>,
    mut proceeds: MessageWriter<Resolve<E>>,
    mut asks: MessageWriter<May<E>>,
    mut choices: MessageWriter<actions::Ask>,
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    mut state: Local<rules::ReplacementState<E>>,
    mut rules_and_game: ParamSet<(
        rules::Rules,
        Game,
        Res<actions::AskQueue>,
        ResMut<stack::ResolutionMayState>,
    )>,
) {
    let queue_empty = rules_and_game.p2().is_empty();
    let game = rules_and_game.p1();
    let left = game.players_who_left();
    let apnap_order = game.players_in_apnap_order();
    let answers_rules = rules_and_game.p0();
    let state = &mut *state;
    discard_players_who_left(state, &answers_rules, &left);
    let queue_clear = queue_empty && state.pending.iter().all(|entry| entry.remaining.is_empty());
    let matured = mature_delayed(&mut state.delayed, &answers_rules, queue_clear);
    let answered_messages: Vec<actions::Answered> = answers.read().cloned().collect();
    apply_answers(
        &answered_messages,
        &mut state.pending,
        &answers_rules,
        &mut commands,
        &mut asks,
        &mut state_based_actions_performed,
        &mut state.entering,
        &mut state.delayed,
        &mut state.sequence,
    );
    let mut choices_to_ask: Vec<rules::PendingReplacement<E>> = Vec::new();
    let mut held =
        !state.delayed.is_empty() || state.pending.iter().any(|entry| !entry.remaining.is_empty());
    for (event, applied) in matured {
        process_attempt(
            event,
            applied,
            &answers_rules,
            &mut proceeds,
            &mut commands,
            &mut asks,
            &mut state_based_actions_performed,
            &mut choices_to_ask,
            &mut state.entering,
        );
        if choices_to_ask.last().is_some_and(|entry| !entry.remaining.is_empty()) {
            state.sequence = true;
            held = true;
        }
    }
    let mut attempts: Vec<(E, Vec<rules::ReplacementInstance>)> = incoming
        .read()
        .map(|attempt| ((**attempt).clone(), Vec::new()))
        .chain(replaced.read().map(|attempt| (attempt.event.clone(), attempt.applied.clone())))
        .collect();
    attempts.sort_by_key(|(event, _)| {
        answers_rules
            .affected_player(event)
            .and_then(|player| apnap_order.iter().position(|candidate| *candidate == player))
            .unwrap_or(apnap_order.len())
    });
    let mut held_attempts: Vec<(E, Vec<rules::ReplacementInstance>)> = Vec::new();
    for (event, applied) in attempts {
        if held {
            held_attempts.push((event, applied));
            continue;
        }
        process_attempt(
            event,
            applied,
            &answers_rules,
            &mut proceeds,
            &mut commands,
            &mut asks,
            &mut state_based_actions_performed,
            &mut choices_to_ask,
            &mut state.entering,
        );
        if choices_to_ask.last().is_some_and(|entry| !entry.remaining.is_empty()) {
            state.sequence = true;
            held = true;
        }
    }
    queue_before_remaining(&mut state.delayed, held_attempts);
    choices_to_ask.sort_by_key(|entry| replacement_rank(entry, &apnap_order));
    for entry in choices_to_ask {
        let Some(choice) = entry.choice.clone() else {
            continue;
        };
        choices.write(actions::Ask(choice));
        state.pending.push(entry);
    }
    if state.sequence {
        rules_and_game.p3().sequence_pending = !state.delayed.is_empty()
            || state.pending.iter().any(|entry| !entry.remaining.is_empty());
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
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        const RIOT_TWICE_GOBLIN: Card = Card {
            name: TestCardName("Riot Twice Goblin"),
            definition: || {
                use vocabulary::prelude::*;
                card! {
                    cards::creature("Riot Twice Goblin", cost![R, G], pt!(2, 2))
                        .subtype(GOBLIN);
                    riot(),
                    riot(),
                }
            },
        };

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

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RIOT_TWICE_GOBLIN]).mana_pool(mana![R, G]), P2]);
        let [twice] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_TWICE_GOBLIN)?;
        game.play([p1.cast(twice).pass_priority(), p2.pass_priority()])?;
        let Some(actions::Choice::Replacement(first)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose the first riot instance");
        };
        assert_eq!(first.options.len(), 4);
        game.play([p1.choose_replacement(0)])?;
        let Some(actions::Choice::Replacement(second)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose the second riot instance");
        };
        assert_eq!(second.options.len(), 2);
        game.play([p1.choose_replacement(0)])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_TWICE_GOBLIN)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RIOT_TWICE_GOBLIN]).mana_pool(mana![R, G]), P2]);
        let [twice] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_TWICE_GOBLIN)?;
        game.play([p1.cast(twice).pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose_replacement(0)])?;
        game.play([p1.choose_replacement(1)])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_TWICE_GOBLIN)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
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
    fn devour_sacrificing_a_creature_enters_with_a_counter_per_creature() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        use crate::HAND;
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, SKY_SKIFF])
                .hand([GORGER_WURM, CAPRICHROME])
                .mana_pool(mana![3, 3, R, G, W]),
            P2,
        ]);
        let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(GORGER_WURM)?;
        let [devourer] = game.player(p1).cards_in(HAND).exactly::<1>(CAPRICHROME)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose creatures to devour");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.id, actions::ChoiceId("702.82a/devour"));
        game.play([p1.sacrifice([bears])])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GORGER_WURM)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));

        game.play([p1.cast(devourer).pass_priority(), p2.pass_priority()])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose artifacts to devour");
        };
        assert_eq!(choice.id, actions::ChoiceId("702.82a/devour"));
        assert!(
            matches!(choice.among, actions::Candidates::Matching { .. }),
            "devour quality picks are Matching: {:?}",
            choice.among
        );
        game.play([p1.sacrifice([skiff])])?;
        assert_eq!(game.last_rejection().cloned(), None);
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert!(game.moved(skiff).to(GRAVEYARD).of(p1));
        Ok(())
    }

    const TWO_DEVOUR_WURMS: Card = Card {
        name: TestCardName("Two Devour Wurms"),
        definition: || {
            use vocabulary::prelude::*;
            cards::sorcery("Two Devour Wurms", cost![R]).spell(creates(2, || {
                use crate::pt;
                vocabulary::card_text::cards::token([RED])
                    .creature(pt!(5, 5))
                    .subtype(GOBLIN)
                    .keyword(vocabulary::keywords::devour(1))
            }))
        },
    };

    #[test]
    fn two_devour_tokens_enter_together_with_nothing_to_sacrifice() -> TestResult {
        use crate::BATTLEFIELD;

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([TWO_DEVOUR_WURMS]).mana_pool(mana![R]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TWO_DEVOUR_WURMS)?;
        game.play([p1.cast(spell).pass_priority(), p2.pass_priority()])?;
        for _ in 0..8 {
            if game.pending_choice().is_some() {
                game.act(p1, actions::Action::Choose(vec![]))?;
            }
            game.tick();
        }
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            2,
            "702.82a: nothing is sacrificed, and both tokens enter"
        );
        Ok(())
    }

    #[test]
    fn amplify_revealing_a_beast_enters_with_a_counter_per_card_revealed() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLOWERING_ROGON, BLASTODERM, BLASTODERM, GRIZZLY_BEARS])
                .mana_pool(mana![5, G]),
            P2,
        ]);
        let [rogon] = game.player(p1).cards_in(HAND).exactly::<1>(GLOWERING_ROGON)?;
        let [first_blastoderm, second_blastoderm] =
            game.player(p1).cards_in(HAND).exactly::<2>(BLASTODERM)?;
        game.play([p1.cast(rogon).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose a Beast card to reveal");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.id, actions::ChoiceId("702.38a/reveal"));
        game.play([p1.reveal([first_blastoderm, second_blastoderm])])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLOWERING_ROGON)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert!(game.card(first_blastoderm).is_in(HAND).of(p1));
        assert!(game.card(second_blastoderm).is_in(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn tribute_paid_by_the_chosen_opponent_enters_with_three_counters() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SNAKE_OF_THE_GOLDEN_GROVE]).mana_pool(mana![4, G]),
            P2,
        ]);
        let [snake] = game.player(p1).cards_in(HAND).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
        game.play([p1.cast(snake).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose an opponent for tribute");
        };
        assert_eq!(choice.player, p1.id);
        game.play([p1.choose_defending_player(p2), p2.accept()])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 3);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.life(p1), 20);
        Ok(())
    }

    #[test]
    fn tribute_unpaid_enters_without_counters_and_you_gain_4_life() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SNAKE_OF_THE_GOLDEN_GROVE]).mana_pool(mana![4, G]),
            P2,
        ]);
        let [snake] = game.player(p1).cards_in(HAND).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
        game.play([p1.cast(snake).pass_priority(), p2.pass_priority()])?;

        game.play([p1.choose_defending_player(p2), p2.decline()])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
        assert_eq!(game.get::<counters::Counters>(entered), None);
        assert_eq!(game.life(p1), 24);
        Ok(())
    }

    #[test]
    fn read_ahead_choosing_the_second_chapter_skips_the_first() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;
        use crate::LORE;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LOVE_SONG_OF_NIGHT_AND_DAY]).mana_pool(mana![2, W]),
            P2,
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Modes(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose a starting chapter as the Saga enters");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.legal, [0, 1, 2].into_iter().collect());
        game.play([TestPlayerActions::of(p1).choose_modes(&[1])])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        assert_eq!(
            game.get::<counters::Counters>(entered).map_or(0, |held| held.get(LORE)),
            2,
            "702.155b: it enters with the chosen number of lore counters"
        );
        assert_eq!(game.stack().count(), 1, "714.2b: chapter II triggered");

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [bird] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BIRD_TOKEN)?;
        assert_eq!(
            game.pt(bird),
            Some(crate::pt!(1, 1)),
            "II: a 1/1 Bird token"
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            0,
            "702.155a: chapter I does not trigger the turn it entered"
        );
        assert_eq!(game.player(p2).cards_in(HAND).count(), 0);
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(LOVE_SONG_OF_NIGHT_AND_DAY));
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
    fn leyline_in_hand_does_not_replace_a_graveyard_move() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LEYLINE_OF_THE_VOID, MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.decline()])?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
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
        let mut idle_ticks = 0;
        while idle_ticks < 100 {
            let pending = game.app.world().resource::<actions::PendingChoice>().as_ref().cloned();
            if let Some(actions::Choice::Replacement(choice)) = pending {
                assert_eq!(choice.player, p1.id);
                game.play([p1.choose_replacement(0)])?;
                idle_ticks = 0;
            } else {
                idle_ticks += 1;
                game.tick();
            }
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

    #[test]
    fn a_draw_the_replacement_itself_makes_comes_before_the_remaining_draws() {
        use crate::players;
        use bevy::prelude::Entity;
        use std::collections::VecDeque;

        use super::queue_before_remaining;

        let draw = |cause: &'static str| events::Draw {
            drawn: Vec::new(),
            player: players::PlayerId(Entity::PLACEHOLDER),
            amount: 1,
            cause: rules::EventId(cause),
        };
        let mut delayed: VecDeque<(events::Draw, Vec<rules::ReplacementInstance>)> =
            VecDeque::from([(draw("remaining"), Vec::new())]);
        queue_before_remaining(
            &mut delayed,
            vec![
                (draw("nested-first"), Vec::new()),
                (draw("nested-second"), Vec::new()),
            ],
        );
        let order: Vec<_> =
            delayed.iter().map(|(event, applied)| (event.clone(), applied.clone())).collect();
        assert_eq!(
            order,
            [
                (draw("nested-first"), Vec::new()),
                (draw("nested-second"), Vec::new()),
                (draw("remaining"), Vec::new()),
            ]
        );
    }

    #[test]
    #[ignore = "known bug: two equal absorb instances on one creature ask a question whose two options are identical; expected: 616.1e \"Any of the applicable replacement and/or prevention effects may be chosen.\" (the same result either way, no question needed); fix: when every applicable option is equal, apply the first (modular twice asks the same question)"]
    fn two_equal_absorb_instances_ask_no_question() -> TestResult {
        use crate::BATTLEFIELD;
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([LYMPH_SLIVER, LYMPH_SLIVER]),
                P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            ]);
        let [sliver, _other] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(LYMPH_SLIVER)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(sliver).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..6 {
            game.tick();
        }
        assert!(
            game.pending_choice().is_none(),
            "616.1e: equal options need no choice"
        );
        Ok(())
    }
}
