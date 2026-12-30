use crate::BATTLEFIELD;
use crate::PLUS_ONE_PLUS_ONE;
use crate::actions;
use crate::counters;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use magic_vocabulary::terms;

const HAZARD_OF_THE_DUNES: Card =
    Card::from_reference(magic_vocabulary::testing::HAZARD_OF_THE_DUNES);

#[test]
fn exhaust_activates_only_once() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([HAZARD_OF_THE_DUNES]).mana_pool(mana![12, G, G]),
        P2,
    ]);
    let [hazard] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HAZARD_OF_THE_DUNES)?;

    game.play([p1.activate_ability(hazard.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 3);
    assert_eq!(
        game.get::<counters::Counters>(hazard),
        Some(expected.clone())
    );
    assert_eq!(game.pt(hazard), Some(crate::pt!(7, 7)));

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: hazard.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: hazard.into()
        })
    );
    assert!(
        game.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *hazard,
                player: p1.id,
                permanent_symbols: 0,
                ability: 0,
            };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        })
        .is_some_and(|verdict| matches!(verdict,
            Some(rules::Legality::Illegal(ref reasons))
                if reasons.contains(&rules::Why::Restriction(events::activate::ONCE)))),
        "the second exhaust is the Datalog 602.5b once restriction"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(game.get::<counters::Counters>(hazard), Some(expected));
    assert_eq!(
        game.did_rows::<events::Activate>()
            .iter()
            .filter(|row| row.arg == *events::Activate::PERMANENT)
            .count(),
        1
    );
    Ok(())
}
