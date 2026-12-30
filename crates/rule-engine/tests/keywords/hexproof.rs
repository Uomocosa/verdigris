use bevy::ecs::system::RunSystemOnce;

use crate::BATTLEFIELD;
use crate::CHOOSE_TARGETS;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::testing::*;

#[test]
fn an_opponent_cannot_target_a_creature_with_hexproof() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
        P2.hand([RANGERS_GUILE]).mana_pool(mana![G]).battlefield([GLADECOVER_SCOUT, GRIZZLY_BEARS]),
    ]);
    let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
    let [guile] = game.player(p2).cards_in(HAND).exactly::<1>(RANGERS_GUILE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.pass_priority(),
        p2.cast(guile).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
    game.tick();

    let err = game.play([p1.cast(blade)]).unwrap_err();
    let [blade_back] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::NoLegalTargets {
            spell: blade_back.into()
        })
    );
    assert!(game.moved(blade).to(HAND).of(p1));
    let choice = actions::PickChoice {
        id: CHOOSE_TARGETS,
        player: p1.id,
        source: Some(blade_back.into()),
        among: actions::Candidates::Matching {
            filter: effects::another(effects::creature() & !effects::black()),
            context: events::AbilityContext {
                spell_or_ability: blade_back.into(),
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::exactly(1),
        ordered: false,
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
            assert!(listed.iter().any(|(entity, legality)| *entity == *bears
                && matches!(
                    legality,
                    rules::Legality::Illegal(reasons)
                    if reasons.contains(&rules::Why::Restriction(
                        keywords::hexproof::CANT_BE_TARGETED
                    ))
                )));
        })
        .unwrap();
    Ok(())
}
#[test]
fn an_opponent_cannot_target_a_creature_with_hexproof_from_black() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DOOM_BLADE, LIGHTNING_BOLT]).mana_pool(mana![1, B, R]),
        P2.battlefield([KNIGHT_OF_GRACE, GRIZZLY_BEARS]),
    ]);
    let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(KNIGHT_OF_GRACE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(blade).targeting(bears)])?;
    let [blade_on_stack] = game.stack().exactly::<1>(DOOM_BLADE)?;
    let choice = actions::PickChoice {
        id: CHOOSE_TARGETS,
        player: p1.id,
        source: Some(*blade_on_stack),
        among: actions::Candidates::Matching {
            filter: effects::creature(),
            context: events::AbilityContext {
                spell_or_ability: *blade_on_stack,
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::exactly(1),
        ordered: false,
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
            assert!(listed.iter().any(|(entity, legality)| *entity == *knight
                && matches!(
                    legality,
                    rules::Legality::Illegal(reasons)
                    if reasons.contains(&rules::Why::Restriction(
                        keywords::hexproof::CANT_BE_TARGETED
                    ))
                )));
            assert!(
                listed
                    .iter()
                    .any(|(entity, legality)| *entity == *bears
                        && *legality == rules::Legality::Legal)
            );
        })
        .unwrap();
    game.play([p1.cast(bolt).targeting(bears)])?;
    let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
    let red_choice = actions::PickChoice {
        id: CHOOSE_TARGETS,
        player: p1.id,
        source: Some(*bolt_on_stack),
        among: actions::Candidates::Matching {
            filter: effects::creature(),
            context: events::AbilityContext {
                spell_or_ability: *bolt_on_stack,
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::exactly(1),
        ordered: false,
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &red_choice, red_choice.player).unwrap();
            assert!(
                listed
                    .iter()
                    .any(|(entity, legality)| *entity == *knight
                        && *legality == rules::Legality::Legal),
                "a non-black spell can target hexproof from black"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn a_controller_can_target_their_own_creature_with_hexproof() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DOOM_BLADE, DOOM_BLADE, DOOM_BLADE])
            .mana_pool(mana![3, B, B, B])
            .battlefield([GLADECOVER_SCOUT, KNIGHT_OF_GRACE]),
        P2.battlefield([TEST_HEXPROOF_WAIVER, TEST_HEXPROOF_WAIVER, GLADECOVER_SCOUT]),
    ]);
    let [blade_first, blade_for_scout, blade_second] =
        game.player(p1).cards_in(HAND).exactly::<3>(DOOM_BLADE)?;
    let [scout] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
    let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KNIGHT_OF_GRACE)?;
    let [waiver_first, waiver_second] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TEST_HEXPROOF_WAIVER)?;
    let [plain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
    game.play([p1.cast(blade_first)])?;
    let actions::Choice::Pick(first_choice) = game
        .app
        .world()
        .get_resource::<actions::PendingChoice>()
        .and_then(|pending| (**pending).clone())
        .expect("a pending target choice")
    else {
        panic!("expected a pick choice")
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &first_choice, first_choice.player)
                    .unwrap();
            assert!(
                listed.iter().any(|(entity, legality)| *entity == *waiver_first
                    && *legality == rules::Legality::Legal)
            );
            assert!(
                listed
                    .iter()
                    .any(|(entity, legality)| *entity == *knight
                        && *legality == rules::Legality::Legal),
                "a controller's own black spell can target hexproof from black"
            );
            assert!(listed.iter().any(|(entity, legality)| *entity == *plain
                && matches!(
                    legality,
                    rules::Legality::Illegal(reasons)
                    if reasons.contains(&rules::Why::Restriction(
                        keywords::hexproof::CANT_BE_TARGETED
                    ))
                )));
        })
        .unwrap();
    game.play([TestPlayerActions::of(p1).targeting(waiver_first)])?;
    game.play([
        p1.cast(blade_for_scout).targeting(scout).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [scout_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GLADECOVER_SCOUT)?;
    let [blade_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DOOM_BLADE)?;
    game.play([p1.arrange_graveyard([scout_buried, blade_buried])])?;
    game.play([p1.cast(blade_second)])?;
    let actions::Choice::Pick(second_choice) = game
        .app
        .world()
        .get_resource::<actions::PendingChoice>()
        .and_then(|pending| (**pending).clone())
        .expect("a pending target choice")
    else {
        panic!("expected a pick choice")
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &second_choice, second_choice.player)
                    .unwrap();
            assert!(
                listed.iter().any(|(entity, legality)| *entity == *waiver_second
                    && *legality == rules::Legality::Legal)
            );
            assert!(listed.iter().any(|(entity, legality)| *entity == *plain
                && matches!(
                    legality,
                    rules::Legality::Illegal(reasons)
                    if reasons.contains(&rules::Why::Restriction(
                        keywords::hexproof::CANT_BE_TARGETED
                    ))
                )));
        })
        .unwrap();
    game.play([TestPlayerActions::of(p1).targeting(waiver_second)])?;
    assert!(game.moved(scout).to(GRAVEYARD).of(p1));
    assert!(game.moved(blade_for_scout).to(GRAVEYARD).of(p1));
    let [_waiver_first, _waiver_second] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TEST_HEXPROOF_WAIVER)?;
    Ok(())
}
#[test]
fn an_opponent_cannot_target_a_player_with_hexproof() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        P2.battlefield([LEYLINE_OF_SANCTITY]),
    ]);
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.cast(bolt)])?;
    assert_eq!(game.target_choice(), Some(pick(1).from([*p1])));
    let actions::Choice::Pick(choice) = game
        .app
        .world()
        .get_resource::<actions::PendingChoice>()
        .and_then(|pending| (**pending).clone())
        .expect("a pending target choice")
    else {
        panic!("expected a pick choice");
    };
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            let listed =
                datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
            assert!(listed.iter().any(
                |(entity, legality)| *entity == *p1 && *legality == rules::Legality::Legal
            ));
            assert!(listed.iter().any(|(entity, legality)| *entity == *p2
                && matches!(
                    legality,
                    rules::Legality::Illegal(reasons)
                    if reasons.contains(&rules::Why::Restriction(
                        keywords::hexproof::CANT_BE_TARGETED
                    ))
                )));
        })
        .unwrap();
    Ok(())
}
#[test]
fn a_controller_can_target_themself_with_hexproof() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1,
        P2.battlefield([LEYLINE_OF_SANCTITY]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(p2).end_turn(),
        p1.end_turn(),
    ])?;
    assert_eq!(game.life(p2), 17);
    Ok(())
}
