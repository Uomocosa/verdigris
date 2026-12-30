use crate::BATTLEFIELD;
use crate::PLUS_ONE_PLUS_ONE;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::terms;

#[test]
fn outlast_pays_cost_taps_and_puts_a_plus_one_plus_one_counter_on_resolution() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
        P2,
    ]);
    let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

    game.play([p1.activate_ability(ancestor.activated_ability())])?;
    game.tick();

    assert!(game.last_rejection().is_none());
    assert!(game.is_tapped(ancestor));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(game.stack().has_trigger(DISOWNED_ANCESTOR.trigger()));

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let mut counters = counters::Counters::default();
    counters.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(ancestor), Some(counters));
    assert_eq!(game.pt(ancestor), Some(crate::pt!(1, 5)));
    Ok(())
}

#[test]
fn outlast_cannot_be_activated_during_combat() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.battlefield([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
            P2,
        ]);
    let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: ancestor.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: ancestor.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}

#[test]
fn outlast_cannot_be_activated_when_tapped() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield_tapped([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
        P2,
    ]);
    let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: ancestor.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: ancestor.into()
        })
    );
    assert!(game.stack().is_empty());
    assert!(game.is_tapped(ancestor));
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *ancestor,
                player: p1.id,
                permanent_symbols: 1,
                ability: 0,
            };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        })
        .is_some_and(|verdict| matches!(verdict,
            Some(rules::Legality::Illegal(ref reasons))
                if reasons.contains(&rules::Why::Restriction(events::activate::TAP_SYMBOL_ON_TAPPED)))),
        "the tapped rejection is the Datalog 107.5 restriction"
    );
    Ok(())
}
