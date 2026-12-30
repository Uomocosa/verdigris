use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn steeling_stance_forecasts_only_during_its_owners_upkeep_once() -> TestResult {
    let (mut main_phase, [p1, _p2]) = MockGame::new([
        P1.hand([STEELING_STANCE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![W]),
        P2,
    ]);
    let [stance] = main_phase.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;
    let [bears] = main_phase.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    main_phase.act(
        p1,
        actions::Action::ActivateAbility {
            source: stance.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        main_phase.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: stance.into()
        })
    );
    assert_eq!(main_phase.pt(bears), Some(crate::pt!(2, 2)));

    let (mut upkeep, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Upkeep).players([
        P1.hand([STEELING_STANCE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![W]),
        P2,
    ]);
    let [stance] = upkeep.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;
    let [bears] = upkeep.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    upkeep.play([p1.activate_ability(stance.activated_ability()).targeting(bears)])?;
    upkeep.play([p1.pass_priority(), p2.pass_priority()])?;
    upkeep.tick();
    upkeep.tick();

    assert!(upkeep.last_rejection().is_none());
    assert_eq!(upkeep.pt(bears), Some(crate::pt!(3, 3)));
    assert!(upkeep.card(stance).is_in(HAND).of(p1));
    assert_eq!(upkeep.mana_pool(p1), cards::ManaPool::EMPTY);

    upkeep.act(
        p1,
        actions::Action::ActivateAbility {
            source: stance.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        upkeep.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: stance.into()
        })
    );
    assert!(
        upkeep
            .read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *stance,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
            Some(rules::Legality::Illegal(ref reasons))
                if reasons.contains(&rules::Why::Restriction(events::activate::ONCE_EACH_TURN)))),
        "the second forecast is the Datalog 602.5b once-each-turn restriction"
    );
    assert_eq!(upkeep.pt(bears), Some(crate::pt!(3, 3)));
    assert_eq!(
        upkeep
            .did_rows::<events::Activate>()
            .iter()
            .filter(|row| row.arg == *events::Activate::PERMANENT)
            .count(),
        1
    );
    Ok(())
}

#[test]
fn steeling_stance_forecast_out_of_turn_is_rejected_for_priority() -> TestResult {
    let (mut other_upkeep, [p1, p2]) = MockGame::builder()
        .turn(2, turns::Step::Upkeep)
        .players([P1.hand([STEELING_STANCE]).mana_pool(mana![W]), P2.active()]);
    let [stance] = other_upkeep.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;

    assert_eq!(other_upkeep.turn().active, p2.id);
    other_upkeep.act(
        p1,
        actions::Action::ActivateAbility {
            source: stance.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        other_upkeep.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: stance.into()
        })
    );
    let verdict = other_upkeep.read_rules(|answers, _legal| {
        let event = events::Activate {
            permanent: *stance,
            player: p1.id,
            permanent_symbols: 0,
            ability: 0,
        };
        datalog::Solver::legality(answers, &event, p1.id).unwrap()
    });
    assert_eq!(
        verdict,
        Some(Some(rules::Legality::Illegal(vec![
            rules::Why::Restriction(events::activate::NO_PRIORITY),
            rules::Why::Restriction(events::activate::ONLY_IF),
        ]))),
        "out of turn the forecast lacks priority (117.1b) and fails its only_if (702.57b/602.1b): activate only during your upkeep"
    );
    Ok(())
}
