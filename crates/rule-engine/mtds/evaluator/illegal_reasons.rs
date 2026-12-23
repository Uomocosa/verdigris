use std::collections::HashMap;

use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn illegal_reasons<E: Event>(
    rules: &rules::Rules,
    event: &E,
    proposal: Option<&HashMap<Entity, u32>>,
) -> Vec<rules::Why> {
    let waived = |restriction: &rules::Restriction| {
        rules.waived(
            event,
            rules::Target::Restriction(restriction.id),
            restriction.unwaivable,
            proposal,
        )
    };
    let restriction_checked_by_declaration = *E::ID == *events::DeclareBlocker::ID;
    let holder_changes = if restriction_checked_by_declaration {
        Vec::new()
    } else {
        rules.holder_changes(event, rules::Target::event::<E>())
    };
    if E::ID == events::MoveToZone::ID {
        bevy::log::trace!(
            target: "verdigris::legality",
            object = ?event.arg(events::MoveToZone::OBJECT),
            to = ?event.arg(events::MoveToZone::TO),
            from = ?event.arg(events::MoveToZone::FROM),
            changes = ?holder_changes,
            "move legality"
        );
    }
    let added: Vec<rules::Restriction> = holder_changes
        .into_iter()
        .filter_map(|change| match change {
            rules::Change::Restrict { restriction, .. } => Some(restriction),
            _ => None,
        })
        .collect();
    let mut reasons: Vec<rules::Why> = rules::Rules::base_restrictions::<E>()
        .into_iter()
        .chain(added)
        .filter(|restriction| !waived(restriction))
        .filter(|restriction| {
            !rules.eval_with_proposal(
                &restriction.condition.bind(event),
                event,
                None,
                proposal,
                false,
            )
        })
        .map(|restriction| rules::Why::Restriction(restriction.id))
        .collect();
    if !rules.performs(event) {
        reasons.push(rules::Why::NotPerformable);
    }
    reasons
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::testing::*;

    use super::illegal_reasons;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *bears,
                            player: p1.id
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_tapped_creature_fails_an_untapped_restriction() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([P1, P2.battlefield_tapped([GRIZZLY_BEARS])]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *bears,
                            player: p2.id
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(UNTAPPED)]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_waived_restriction_is_skipped_for_the_waiving_creature() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield_tapped([TEST_RULE_WAIVER]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *waiver,
                            player: p1.id
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_restriction_that_does_not_hold_is_illegal() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TEST_RULE_RESTRICTION]), P2]);
        let [restriction] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_RESTRICTION)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<RestrictedRule>(
                        &answers,
                        &RestrictedRule {
                            attacker: *restriction,
                            player: p1.id
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_RULE_RESTRICTION.restriction::<RestrictedRule>().unwrap(),
                    )]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_allowance_satisfies_a_failing_restriction_when_its_alternative_holds() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([
            P1.battlefield([TEST_RULE_ALLOWANCE]),
            P2.battlefield_tapped([WIND_DRAKE]),
        ]);
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(
                    &rules::has_keyword(keywords::flying().id).of(TestRule::ATTACKER),
                    &TestRule {
                        attacker: *drake,
                        player: p2.id
                    },
                    None,
                ));
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *drake,
                            player: p2.id
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_allowance_leaves_a_failing_restriction_when_its_alternative_fails() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([
            P1.battlefield([TEST_RULE_ALLOWANCE]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!answers.eval(
                    &rules::has_keyword(keywords::flying().id).of(TestRule::ATTACKER),
                    &TestRule {
                        attacker: *bears,
                        player: p2.id
                    },
                    None,
                ));
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *bears,
                            player: p2.id
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(UNTAPPED)]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_unwaivable_restriction_is_not_satisfied_by_as_though() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield_tapped([TEST_RULE_WAIVER]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<AbsoluteRule>(
                        &answers,
                        &AbsoluteRule {
                            attacker: *waiver,
                            player: p1.id
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(UNTAPPED)]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_only_if_for_the_player_that_does_not_hold_is_illegal() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_PLAYER_RESTRICTION, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<TestRule>(
                        &answers,
                        &TestRule {
                            attacker: *bears,
                            player: p1.id
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_PLAYER_RESTRICTION.restriction::<TestRule>().unwrap(),
                    )]
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_gain_life_is_illegal_for_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_CANT_DISCARD]), P2]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CANT_DISCARD)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::GainLife>(
                        &answers,
                        &events::GainLife {
                            player: p1.id,
                            amount: 3
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_CANT_DISCARD.restriction::<events::GainLife>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::GainLife>(
                        &answers,
                        &events::GainLife {
                            player: p2.id,
                            amount: 3
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_mill_is_illegal_for_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_CANT_DISCARD]), P2]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CANT_DISCARD)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::Mill>(
                        &answers,
                        &events::Mill {
                            player: p1.id,
                            amount: 5,
                            cause: rules::EventId("608.2/resolve"),
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_CANT_DISCARD.restriction::<events::Mill>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::Mill>(
                        &answers,
                        &events::Mill {
                            player: p2.id,
                            amount: 5,
                            cause: rules::EventId("608.2/resolve"),
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_create_tokens_is_illegal_for_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_CANT_DISCARD]), P2]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CANT_DISCARD)?;
        game.pass_priority()?;
        let own_token = game.app.world_mut().spawn(cards::Controller(p1.id)).id();
        let other_token = game.app.world_mut().spawn(cards::Controller(p2.id)).id();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::Create>(
                        &answers,
                        &events::Create { token: own_token },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_CANT_DISCARD.restriction::<events::Create>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::Create>(
                        &answers,
                        &events::Create { token: other_token },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_gain_life_leaves_lose_life_legal() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TEST_CANT_DISCARD]), P2]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CANT_DISCARD)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::GainLife>(
                        &answers,
                        &events::GainLife {
                            player: p1.id,
                            amount: 3
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_CANT_DISCARD.restriction::<events::GainLife>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::LoseLife>(
                        &answers,
                        &events::LoseLife {
                            player: p1.id,
                            amount: 3
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_destroy_is_illegal_for_the_protected_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_SAFE_HAVEN, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [protected] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [exposed] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::Destroy>(
                        &answers,
                        &events::Destroy {
                            permanent: *protected,
                            cause: crate::RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_SAFE_HAVEN.restriction::<events::Destroy>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::Destroy>(
                        &answers,
                        &events::Destroy {
                            permanent: *exposed,
                            cause: crate::RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_counter_is_illegal_for_the_protected_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_SAFE_HAVEN, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [protected] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [exposed] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::Counter>(
                        &answers,
                        &events::Counter {
                            spell: *protected,
                            cause: crate::RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_SAFE_HAVEN.restriction::<events::Counter>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::Counter>(
                        &answers,
                        &events::Counter {
                            spell: *exposed,
                            cause: crate::RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_enter_battlefield_is_illegal_for_the_protected_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_NO_TOKENS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [protected] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let entering = events::MoveToZone {
            exiled_by: None,
            object: *protected,
            to: battlefield,
            from: None,
            cause: RESOLUTION_CAUSE,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: None,
        };
        let first_entry = entering.clone();
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::MoveToZone>(&answers, &first_entry, None),
                    vec![rules::Why::Restriction(
                        TEST_NO_TOKENS.restriction::<events::MoveToZone>().unwrap(),
                    )]
                );
            })
            .unwrap();
        let protected_entity = *protected;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: bevy::prelude::Commands| {
                commands.entity(protected_entity).insert(cards::Controller(p2.id));
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::MoveToZone>(&answers, &entering, None),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cant_aimed_at_deal_damage_is_illegal_for_the_protected_recipient() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_SAFE_HAVEN, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [protected] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [exposed] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    illegal_reasons::<events::DealDamage>(
                        &answers,
                        &events::DealDamage {
                            source: *exposed,
                            recipient: *protected,
                            amount: 3,
                            cause: RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    vec![rules::Why::Restriction(
                        TEST_SAFE_HAVEN.restriction::<events::DealDamage>().unwrap(),
                    )]
                );
                assert_eq!(
                    illegal_reasons::<events::DealDamage>(
                        &answers,
                        &events::DealDamage {
                            source: *exposed,
                            recipient: *exposed,
                            amount: 3,
                            cause: RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    Vec::new()
                );
                assert_eq!(
                    illegal_reasons::<events::DealDamage>(
                        &answers,
                        &events::DealDamage {
                            source: *protected,
                            recipient: *exposed,
                            amount: 3,
                            cause: RESOLUTION_CAUSE,
                        },
                        None,
                    ),
                    Vec::new()
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_source_that_would_deal_zero_damage_deals_no_damage_at_all() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let zero = events::DealDamage {
                    source: *bears,
                    recipient: *p1,
                    amount: 0,
                    cause: RESOLUTION_CAUSE,
                };
                let one = events::DealDamage { amount: 1, ..zero };
                assert_eq!(
                    illegal_reasons(&answers, &zero, None),
                    vec![rules::Why::Restriction(events::deal_damage::ZERO_DAMAGE)]
                );
                assert_eq!(illegal_reasons(&answers, &one, None), Vec::new());
            })
            .unwrap();
        Ok(())
    }
}
