use bevy::prelude::Entity;
use magic_vocabulary::logic::EventWithSource;

use crate::comprehensive_rules;
use crate::effects;
use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;

#[rustfmt::skip]
pub fn replacements<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> Vec<(rules::ReplacementInstance, rules::ReplacementOutcome)> {
    let target = rules::Target::event::<E>();
    let mut used_instances: Vec<(Entity, rules::Change)> = Vec::new();
    let mut found: Vec<(rules::ReplacementInstance, rules::ReplacementOutcome)> = answers
        .holder_changes(event, target)
        .into_iter()
        .filter_map(|change| {
            let (holder, when, outcome) = match &change {
                rules::Change::Instead { holder, when, then } => (
                    *holder,
                    when,
                    rules::ReplacementOutcome::Replaced(then.clone()),
                ),
                rules::Change::Modify {
                    holder,
                    when,
                    modification,
                } => (
                    *holder,
                    when,
                    rules::ReplacementOutcome::Modified(modification.clone()),
                ),
                rules::Change::Prevent {
                    holder,
                    when,
                    amount,
                } => {
                    let context = rules::EffectContext::for_event(event, answers, &[], &[]);
                    let prevented = rules::EffectPerformer.resolve_amount(amount, &context);
                    (*holder, when, rules::ReplacementOutcome::Prevented(prevented))
                }
                _ => return None,
            };
            if matches!(&outcome, rules::ReplacementOutcome::Replaced(rules::Then::Effects(effects)) if effects.iter().flat_map(|effect| std::iter::successors(Some(effect), |node| node.then.as_deref())).any(|node| matches!(node.kind, magic_vocabulary::terms::EffectKind::Exile | magic_vocabulary::terms::EffectKind::ExileObjects(_))))
                && E::ID == magic_vocabulary::events::MoveToZone::ID
                && event
                    .arg(magic_vocabulary::events::MoveToZone::TO)
                    .and_then(|value| value.entity())
                    .is_some_and(|zone| {
                        answers.zones.contains(magic_vocabulary::terms::ZoneName::Exile, zone)
                    })
            {
                return None;
            }
            let affected = answers.resolve(holder, event).and_then(|value| match value {
                rules::ArgValue::Player(player) => Some(*player),
                found => found.entity(),
            })?;
            let source = answers.replacement_source(&used_instances, &change, target, affected)?;
            let viewed = EventWithSource { event: event.clone(), source, pair: None };
            let holds = answers.eval(&when.bind(&viewed), &viewed, None);
            bevy::log::trace!(
                target: "verdigris::614",
                ?holder,
                ?affected,
                source = ?source,
                holds,
                when = ?when,
                "614: replacement considered"
            );
            if !holds {
                return None;
            }
            used_instances.push((source, change.clone()));
            let pair = answers.continuous_abilities(source).iter().find_map(|ability| {
                matches!(&ability.modification, effects::Modification::Rule(candidate)
                    if candidate.change == change && candidate.target.covers(&target))
                .then_some(ability.pair)?
            });
            Some((
                rules::ReplacementInstance {
                    source,
                    change: rules::RuleChange {
                        target,
                        change: change.clone(),
                    },
                    pair,
                },
                outcome,
            ))
        })
        .collect();
    if E::ID == events::MoveToZone::ID
        && let Some(object) = event.arg(events::MoveToZone::OBJECT).and_then(|value| value.entity())
        && let Some(to) = event.arg(events::MoveToZone::TO).and_then(|value| value.entity())
        && let Some(commander) = comprehensive_rules::r903_9b_commander_to_command_zone_instead::r903_9b_commander_to_command_zone_instead(answers, object, to)
    {
        found.push(commander);
    }
    found
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::STACK;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::replacements;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([LABORATORY_MANIAC]), P2]);
        let player = p1.id;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let changes: Vec<_> =
                    replacements(&answers, &events::DrawFromEmptyLibrary { player })
                        .into_iter()
                        .map(|(_, outcome)| outcome)
                        .collect();
                assert_eq!(
                    changes,
                    vec![rules::ReplacementOutcome::Replaced(rules::Then::Effects(
                        vec![crate::effects::win_the_game().affected_by(rules::YOU)]
                    ))]
                );
                assert_eq!(
                    replacements(&answers, &events::LoseGame { player }),
                    Vec::new()
                );
            })
            .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE]).mana_pool(mana![1, U]),
            P2.battlefield([LABORATORY_MANIAC]),
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [maniac] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(LABORATORY_MANIAC)?;
        let owner = p2.id;
        game.play([
            p1.cast(ripple).targeting(maniac).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    replacements(&answers, &events::DrawFromEmptyLibrary { player: owner })
                        .is_empty(),
                    "702.26b: a phased-out permanent's replacement effect does not apply"
                );
            })
            .unwrap();
        let (mut game, [p1, _]) =
            MockGame::new([P1.graveyard([THINK_TWICE]).mana_pool(mana![2, U]), P2]);
        let [twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast_in_form(
            twice,
            magic_vocabulary::terms::CastForm::Alternative(
                magic_vocabulary::terms::KeywordId("702.34a/flashback"),
                0,
            ),
        )])?;
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        let from = game.zone_entity(p1, STACK).unwrap();
        let to_graveyard = game.zone_entity(p1, GRAVEYARD).unwrap();
        let to_exile = game.zone_entity(p1, EXILE).unwrap();
        let spell = *on_stack;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let leaving_to_graveyard = events::MoveToZone {
                    exiled_by: None,
                    object: spell,
                    from: Some(from),
                    to: to_graveyard,
                    cause: rules::EventId("614.1a/replacement"),
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    enters_face: None,
                    library_position: None,
                    then: None,
                };
                assert_eq!(
                    replacements(&answers, &leaving_to_graveyard).len(),
                    1,
                    "702.34a: flashback exiles the spell leaving the stack to the graveyard"
                );
                let leaving_to_exile = events::MoveToZone {
                    to: to_exile,
                    ..leaving_to_graveyard
                };
                assert!(
                    replacements(&answers, &leaving_to_exile).is_empty(),
                    "exiling a spell instead of exiling it is not a replacement"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn every_applicable_instead_is_returned() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([TEST_KALITAS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        let from = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let to = game.zone_entity(p2, GRAVEYARD).unwrap();
        let buried = events::MoveToZone {
            exiled_by: None,
            object: *bears,
            from: Some(from),
            to,
            cause: rules::EventId("701.8a/destroy"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let options = replacements(&answers, &buried);
                assert_eq!(options.len(), 2);
                let (first_instance, first_outcome) = &options[0];
                assert_eq!(
                    first_instance.change.target,
                    rules::Target::event::<events::MoveToZone>()
                );
                assert_eq!(
                    *first_outcome,
                    rules::ReplacementOutcome::Replaced(rules::Then::Effects(vec![
                        events::MoveToZone::OBJECT.exile()
                    ]))
                );
            })
            .unwrap();
        Ok(())
    }
}
