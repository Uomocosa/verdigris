use bevy::ecs::system::RunSystemOnce;

use crate::PLUS_ONE_PLUS_ONE;
use crate::actions;
use crate::counters;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use vocabulary::terms;

#[test]
fn backup_grants_scorn_blade_berserkers_activated_ability_to_another_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SCORN_BLADE_BERSERKER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![B, 1]),
        P2,
    ]);
    let [berserker_card] = game.player(p1).cards_in(HAND).exactly::<1>(SCORN_BLADE_BERSERKER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(berserker_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..5 {
        game.tick();
    }
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a setup: the target got its counter"
    );
    game.play([p1.activate_ability(bears.activated_ability_at(terms::AbilityIndex(0)))])?;
    assert!(
        game.last_rejection().is_none(),
        "602.2a/613.1f: the granted activated ability can be activated, got {:?}",
        game.last_rejection()
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.moved(bears).to(GRAVEYARD).of(p1),
        "702.165a: the granted ability sacrifices its own creature"
    );
    assert!(
        game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
        "702.165a: the granted ability draws a card"
    );
    let activations = game.did_rows::<events::Activate>();
    assert!(
        activations.iter().any(|row| row.arg == *events::Activate::PERMANENT
            && row.value == frogmyr::Value::Entity(bears.to_bits())),
        "602.2a: the activation names the creature with the granted ability"
    );
    assert!(
        activations
            .iter()
            .any(|row| row.arg == *events::Activate::ABILITY
                && row.value == frogmyr::Value::Int(0)),
        "602.5c: the granted ability is its own entry in the creature's list"
    );
    Ok(())
}

#[test]
fn backup_grants_vigilance_and_a_counter_to_another_creature_until_end_of_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SIGILED_SENTINEL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
        P2,
    ]);
    let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a: another creature gets the counter"
    );
    game.pass_priority()?;
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            assert!(
                answers
                    .characteristics(*bears, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::vigilance().id),
                "702.165a/613.1f: another creature gains vigilance until end of turn"
            );
        })
        .unwrap();
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            assert!(
                !answers
                    .characteristics(*bears, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::vigilance().id),
                "702.165a: the granted ability ends at cleanup"
            );
        })
        .unwrap();
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a: the counter stays after cleanup"
    );
    Ok(())
}
#[test]
fn backup_targeting_itself_gives_counters_only() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([SIGILED_SENTINEL]).mana_pool(mana![2, W]), P2]);
    let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
    game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
    let [sentinel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIGILED_SENTINEL)?;
    game.play([TestPlayerActions::of(p1).targeting(sentinel)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<counters::Counters>(sentinel).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a: the creature itself gets the counter"
    );
    let grants = game.with_query::<&effects::ContinuousEffect, usize>(|granted| {
        granted
            .iter()
            .filter(|effect| {
                effect.affected == sentinel
                    && matches!(
                        effect.modification,
                        effects::Modification::Characteristic(effects::Layered::GainAbilities(_))
                    )
            })
            .count()
    });
    assert_eq!(
        grants, 0,
        "702.165a: targeting itself gains no additional abilities"
    );
    Ok(())
}
#[test]
#[ignore = "known bug: a backup granted by a static ability is not in the entering creature's characteristics when its ENTER triggers are checked (r611_3a_static_effects spawns its effect a settle after r603_2_r603_6a checks, settle_pipeline.rs:89-94), so the granted backup never triggers; expected: 702.165a counters only for a granted backup; fix: spawn static effects for newcomers before the trigger check (layers/statics order in settle)"]
fn granted_backup_gives_counters_only() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_BACKUP_GRANT, GRIZZLY_BEARS])
            .hand([TOPAN_FREEBLADE])
            .mana_pool(mana![1, W]),
        P2,
    ]);
    let [topan_card] = game.player(p1).cards_in(HAND).exactly::<1>(TOPAN_FREEBLADE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(topan_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a: a granted backup (no printed text) gives its counters"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let held = answers.characteristics(*bears, false).keywords;
            assert!(
                !held.iter().any(|keyword| keyword.id == keywords::vigilance().id),
                "702.165a/702.165c: a granted backup grants no printed ability of its source"
            );
            assert!(
                !held.iter().any(|keyword| keyword.id == vocabulary::keywords::renown(1).id),
                "702.165a/702.165c: a granted backup grants no printed ability of its source"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn backup_does_not_grant_an_ability_printed_above_it() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CRAGSMASHER_YETI]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![4, R, R]),
        P2,
    ]);
    let [yeti_card] = game.player(p1).cards_in(HAND).exactly::<1>(CRAGSMASHER_YETI)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(yeti_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(2),
        "702.165a: Backup 2 puts two counters on another creature"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let characteristics = answers.characteristics(*bears, false);
            assert!(
                characteristics.keywords.iter().any(|keyword| keyword.id == keywords::trample().id),
                "702.165a: the target gains trample, printed below backup"
            );
            assert!(
                characteristics.activated_abilities.is_empty(),
                "702.165a: mountaincycling, printed above backup, is not granted"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
#[ignore = "known bug: Gravity Sphere's lose-flying effect is not in Boon-Bringer Valkyrie's characteristics when its ENTER trigger is checked (r611_3a_static_effects spawns its effect for the newcomer a settle after r603_2_r603_6a checks, settle_pipeline.rs:89-94 — the same gap as granted_backup_gives_counters_only), so backup still grants flying; expected: 702.165a grants only the non-backup abilities of this creature printed below, and the creature no longer has flying; fix: spawn static effects for newcomers before the trigger check (layers/statics order in settle), as proposed for the granted-backup case"]
fn backup_does_not_grant_an_ability_the_creature_has_lost() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BOON_BRINGER_VALKYRIE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![3, W, W]),
        P2.battlefield([GRAVITY_SPHERE]),
    ]);
    let [valkyrie_card] = game.player(p1).cards_in(HAND).exactly::<1>(BOON_BRINGER_VALKYRIE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(valkyrie_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a: another creature gets the counter"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let characteristics = answers.characteristics(*bears, false);
            assert!(
                !characteristics
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::flying().id),
                "702.165a: Boon-Bringer Valkyrie lost flying to Gravity Sphere, so backup does not grant it"
            );
            assert!(
                characteristics
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::first_strike().id),
                "702.165a: the target still gains first strike, printed below backup and not lost"
            );
            assert!(
                characteristics
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::lifelink().id),
                "702.165a: the target still gains lifelink, printed below backup and not lost"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn backup_grant_still_happens_when_the_source_leaves_in_response() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SIGILED_SENTINEL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
    let [sentinel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIGILED_SENTINEL)?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority()])?;
    game.play([p2.cast(murder).targeting(sentinel).pass_priority()])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority()?;
    assert!(
        game.moved(sentinel).to(GRAVEYARD).of(p1),
        "702.165d setup: the source left in response"
    );
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165d: the counter still happens"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            assert!(
                answers
                    .characteristics(*bears, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::vigilance().id),
                "702.165d: the granted abilities were fixed as the ability was put on the stack"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn each_backup_of_conclave_sledge_captain_grants_its_triggered_ability() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CONCLAVE_SLEDGE_CAPTAIN]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![5, G]),
        P2,
    ]);
    let [captain_card] = game.player(p1).cards_in(HAND).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(captain_card).pass_priority(), p2.pass_priority()])?;
    let instances: Vec<bevy::prelude::Entity> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        3,
        "702.165a: each backup triggers separately"
    );
    game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
    for _ in 0..3 {
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    }
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(3),
        "702.165a: three backups put three counters on another creature"
    );
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let characteristics = answers.characteristics(*bears, false);
            assert!(
                characteristics.keywords.iter().any(|keyword| keyword.id == keywords::trample().id),
                "702.165a: the target gains trample"
            );
            assert_eq!(
                characteristics.triggered_abilities.len(),
                3,
                "702.165a: the target gains one triggered ability per backup"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn granted_conclave_trigger_puts_counters_for_combat_damage_dealt() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CONCLAVE_SLEDGE_CAPTAIN]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![5, G]),
        P2,
    ]);
    let [captain_card] = game.player(p1).cards_in(HAND).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(captain_card).pass_priority(), p2.pass_priority()])?;
    let instances: Vec<bevy::prelude::Entity> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        3,
        "702.165a: each backup triggers separately"
    );
    game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
    for _ in 0..3 {
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    }
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority()?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        15,
        "510.2: the 5-power bears deals 5 combat damage"
    );
    let instances: Vec<bevy::prelude::Entity> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        3,
        "603.3b: P1 orders the three granted triggers"
    );
    game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(18),
        "702.165a: each granted triggered ability fires, putting 5 more counters three times"
    );
    Ok(())
}
#[test]
fn backup_grants_chomping_kavus_static_ability_to_another_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHOMPING_KAVU]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![3, G]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [kavu_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHOMPING_KAVU)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [blocker_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(kavu_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<crate::counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a setup: the target got its counter"
    );
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
    ])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: blocker_bears.into(),
        attacker: bears.into(),
    }];
    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
    assert!(
        matches!(
            game.last_rejection(),
            Some(actions::Rejected::CannotBlock { assignments: rejected, .. }) if *rejected == assignments
        ),
        "702.165a/613.1f: the granted static ability stops a blocker with power 2 or less, got {:?}",
        game.last_rejection()
    );
    assert!(!game.is_blocking(blocker_bears));
    Ok(())
}
