use crate::PLUS_ONE_PLUS_ONE;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::rust;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::zones;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use magic_vocabulary::terms;

#[test]
fn scavenge_exiles_from_the_graveyard_and_puts_counters_equal_to_last_known_power() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([DREG_MANGLER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![3, B, G]),
        P2,
    ]);
    let [mangler] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREG_MANGLER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(mangler.activated_ability()).targeting(bears)])?;
    game.tick();

    assert!(game.last_rejection().is_none());
    assert!(game.stack().has_trigger(DREG_MANGLER.trigger()));
    assert!(game.moved(mangler).to(EXILE).of(p1));
    assert!(!game.card(mangler).is_in(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    let [ability] = game.stack().exactly_trigger::<1>(DREG_MANGLER.trigger())?;
    assert!(game.get::<stack::UnpaidCost>(ability).is_none());
    assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *bears);
    assert!(game.get::<zones::LastKnown>(mangler).is_some());

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 3);
    assert_eq!(game.get::<counters::Counters>(bears), Some(expected));
    assert_eq!(game.pt(bears), Some(crate::pt!(5, 5)));
    assert!(
        game.did_rows::<events::PutCounters>()
            .iter()
            .any(|row| row.arg == *events::PutCounters::AMOUNT
                && row.value == frogmyr::Value::Int(3))
    );
    Ok(())
}

#[test]
fn scavenge_cannot_be_activated_from_the_battlefield() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([DREG_MANGLER]).mana_pool(mana![3, B, G]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [mangler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREG_MANGLER)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: mangler.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: mangler.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}

#[test]
fn scavenge_cannot_be_activated_at_instant_speed() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.graveyard([DREG_MANGLER]).mana_pool(mana![3, B, G]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
    let [mangler] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREG_MANGLER)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: mangler.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: mangler.into()
        })
    );
    assert!(game.stack().is_empty());
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *mangler,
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
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *mangler,
                player: p1.id,
                permanent_symbols: 0,
                ability: 0,
            };
            rust::Evaluator::illegal_reasons(&answers.rules, &event, None)
                .contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING))
        })
        .unwrap_or(false),
        "the timing rejection is also the Rust-path 602.5d restriction"
    );
    Ok(())
}
