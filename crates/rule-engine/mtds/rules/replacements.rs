use bevy::prelude::Entity;
use vocabulary::logic::EventWithSource;

use crate::abilities::traits::continuous_applies_ext::ContinuousAppliesExt;
use crate::effects;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

#[rustfmt::skip]
pub fn replacements<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> Vec<(rules::ReplacementInstance, rules::ReplacementOutcome)> {
    let target = rules::Target::event::<E>();
    let mut used_instances: Vec<(Entity, rules::Change)> = Vec::new();
    answers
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
                    (
                        *holder,
                        when,
                        rules::ReplacementOutcome::Prevented(prevented),
                    )
                }
                _ => return None,
            };
            let affected = answers.resolve(holder, event).and_then(|value| match value {
                rules::ArgValue::Player(player) => Some(*player),
                found => found.entity(),
            })?;
            let source = answers
                .static_sources
                .iter()
                .find(|(source, _definition, in_zone)| {
                    !used_instances.contains(&(*source, change.clone()))
                        && answers
                            .continuous_abilities(*source)
                            .iter()
                            .any(|ability| {
                                matches!(&ability.modification,
                                    effects::Modification::Rule(candidate)
                                        if candidate.change == change && candidate.target.covers(&target))
                                    && answers.functions_in_zone(
                                        ability,
                                        ***in_zone,
                                        &[terms::ZoneName::Battlefield, terms::ZoneName::Stack],
                                    )
                                    && ability.applies(answers, *source, affected)
                            })
                })
                .map(|(source, ..)| source)
                .or_else(|| {
                    answers
                        .effects
                        .iter()
                        .find(|effect| {
                            effect.affected == affected
                                && effect.modification
                                    == effects::Modification::Rule(rules::RuleChange {
                                        target,
                                        change: change.clone(),
                                    })
                        })
                        .map(|effect| effect.source.unwrap_or(affected))
                })
                .unwrap_or(affected);
            if used_instances.contains(&(source, change.clone())) {
                return None;
            }
            let viewed = EventWithSource {
                event: event.clone(),
                source,
            };
            if !answers.eval(&when.bind(&viewed), &viewed, None) {
                return None;
            }
            used_instances.push((source, change.clone()));
            Some((
                rules::ReplacementInstance {
                    source,
                    change: rules::RuleChange {
                        target,
                        change: change.clone(),
                    },
                },
                outcome,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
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
