use bevy::ecs::system::RunSystemOnce;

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
use crate::testing::*;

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
