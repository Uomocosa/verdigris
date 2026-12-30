use crate::actions;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn equip_cannot_be_activated_during_combat() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2,
        ]);
    let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: bonesplitter.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: bonesplitter.into()
        })
    );
    assert!(game.stack().is_empty());
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *bonesplitter,
                player: p1.id,
                permanent_symbols: 0,
                ability: 0,
            };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        })
        .is_some_and(|verdict| matches!(verdict,
            Some(rules::Legality::Illegal(ref reasons))
                if reasons.contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING)))),
        "the timing rejection is the Datalog 602.5d restriction"
    );
    Ok(())
}

#[test]
fn equip_cannot_be_activated_while_the_stack_is_not_empty() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![1, R]),
        P2,
    ]);
    let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(bolt).targeting(p2)])?;
    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: bonesplitter.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: bonesplitter.into()
        })
    );
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *bonesplitter,
                player: p1.id,
                permanent_symbols: 0,
                ability: 0,
            };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        })
        .is_some_and(|verdict| matches!(verdict,
            Some(rules::Legality::Illegal(ref reasons))
                if reasons.contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING)))),
        "the nonempty-stack rejection is the Datalog 307.5 restriction"
    );
    Ok(())
}

#[test]
fn equip_cannot_target_an_opponents_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
    let [opponent_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    let err = game
        .play([p1.activate_ability(bonesplitter.activated_ability()).targeting(opponent_bears)])
        .unwrap_err();

    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(opponent_bears.into())
        })
    );
    Ok(())
}
