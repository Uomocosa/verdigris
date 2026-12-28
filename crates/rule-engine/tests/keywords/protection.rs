use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{Entity, Query};

use crate::BATTLEFIELD;
use crate::HAND;
use crate::TARGET;
use crate::actions;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::stack;
use crate::testing::*;
use crate::turns;
use vocabulary::keywords::protection;

#[test]
fn white_knight_has_protection_from_black() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MURDER]).mana_pool(mana![1, B, B]),
        P2.battlefield([WHITE_KNIGHT, GRIZZLY_BEARS]),
    ]);
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(murder).targeting(bears)])?;
    let [murder_on_stack] = game.stack().exactly::<1>(MURDER)?;
    let choice = actions::PickChoice {
        id: TARGET,
        player: p1.id,
        source: Some(*murder_on_stack),
        among: actions::Candidates::Matching {
            filter: effects::creature(),
            context: events::AbilityContext {
                spell_or_ability: *murder_on_stack,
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
            assert!(
                listed.iter().any(|(entity, legality)| *entity == *knight
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::protection::CANT_BE_TARGETED
                        ))
                    )),
                "a black spell cannot target the White Knight"
            );
            assert!(
                listed
                    .iter()
                    .any(|(entity, legality)| *entity == *bears
                        && *legality == rules::Legality::Legal),
                "the same spell can still target an unprotected creature"
            );
        })
        .unwrap();
    Ok(())
}
#[test]
fn a_black_spell_cannot_target_a_creature_with_protection_from_black() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MURDER]).mana_pool(mana![1, B, B]),
        P2.battlefield([WHITE_KNIGHT]),
    ]);
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;

    let err = game.play([p1.cast(murder).targeting(knight)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(knight.into()),
        })
    );
    Ok(())
}
#[test]
#[ignore = "known bug: Murder with only a White Knight to target is listed as a legal cast and rejected only at the target choice, because the listing sees no colour for a stack spell; expected: 702.16b (with 601.2c) — no legal target, so the cast is not listed; fix: read an on-stack spell's colours from Rules::characteristics in entity_facts, as its card types already are"]
fn murder_with_only_a_protected_creature_is_not_listed_as_castable() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.hand([MURDER]).mana_pool(mana![1, B, B]),
        P2.battlefield([WHITE_KNIGHT]),
    ]);
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
    let err = game.play([p1.cast(murder)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::NoLegalTargets {
            spell: murder.into()
        }),
        "702.16b: a permanent with protection can’t be targeted by spells with the stated quality"
    );
    assert!(game.moved(murder).to(HAND).of(p1));
    Ok(())
}

#[test]
fn a_black_creature_cannot_block_a_creature_with_protection_from_black() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WHITE_KNIGHT]),
        P2.battlefield([WALKING_CORPSE, GRIZZLY_BEARS, SILENT_SKIMMER]),
    ]);
    let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
    let [corpse] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [skimmer] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SILENT_SKIMMER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([knight]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority()])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: corpse.into(),
        attacker: knight.into(),
    }];

    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(corpse.into()),
                why: rules::Why::Restriction(protection::CANT_BE_BLOCKED),
            }],
        })
    );
    assert!(!game.is_blocking(corpse));

    game.play([p2.declare_blockers([(bears, knight), (skimmer, knight)])])?;
    assert!(game.is_blocking(bears));
    assert!(game.is_blocking(skimmer));
    Ok(())
}

#[test]
fn protection_from_black_prevents_combat_damage_from_a_black_source() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WANING_WURM]),
        P2.battlefield([WHITE_KNIGHT]),
    ]);
    let [wurm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wurm]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(knight, wurm)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.card(knight).is_in(BATTLEFIELD).of(p2));
    assert_eq!(
        game.damage(knight),
        0,
        "702.16e: all black damage is prevented"
    );
    assert_eq!(
        game.damage(wurm),
        2,
        "the White Knight still deals its first-strike damage"
    );
    Ok(())
}

#[test]
fn a_black_sources_ability_cannot_target_a_creature_with_protection_from_black() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SILUMGAR_BUTCHER]).mana_pool(mana![4, B]).battlefield([GRIZZLY_BEARS]),
        P2.battlefield([WHITE_KNIGHT, WATCHWOLF]),
    ]);
    let [butcher] = game.player(p1).cards_in(HAND).exactly::<1>(SILUMGAR_BUTCHER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
    let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

    game.play([p1.cast(butcher).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([p1.sacrifice([bears])])?;
    assert!(game.target_choice().is_some());

    game.app
        .world_mut()
        .run_system_once(
            move |answers: datalog::Answers, abilities: Query<(Entity, &stack::AbilityOnStack)>| {
                let (instance, _) = abilities.single().unwrap();
                let choice = actions::PickChoice {
                    id: TARGET,
                    player: p1.id,
                    source: Some(instance),
                    among: actions::Candidates::Matching {
                        filter: effects::creature(),
                        context: events::AbilityContext {
                            spell_or_ability: instance,
                        },
                        check: actions::CandidateCheck::BecomeTarget,
                    },
                    count: actions::Count::exactly(1),
                    ordered: false,
                };
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *knight
                        && matches!(
                            legality,
                            rules::Legality::Illegal(reasons)
                            if reasons.contains(&rules::Why::Restriction(
                                protection::CANT_BE_TARGETED
                            ))
                        )),
                    "an ability from a black source cannot target the White Knight"
                );
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *wolf
                        && *legality == rules::Legality::Legal),
                    "the same ability can still target an unprotected creature"
                );
            },
        )
        .unwrap();
    Ok(())
}
