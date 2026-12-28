use crate::cards;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use crate::{MONSTROUS, PLUS_ONE_PLUS_ONE};

#[test]
fn monstrosity_adds_counters_and_marks_the_permanent_only_once() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([NESSIAN_ASP]).mana_pool(mana![19, G, G, G]), P2]);
    let [asp_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(NESSIAN_ASP)?;

    game.play([p1.cast(asp_in_hand).pass_priority(), p2.pass_priority()])?;
    let [asp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NESSIAN_ASP)?;
    assert!(game.has::<cards::SummoningSick>(asp));

    game.play([p1.activate_ability(asp.activated_ability())])?;
    assert!(game.last_rejection().is_none());
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let mut monstrous = counters::Counters::default();
    monstrous.add(PLUS_ONE_PLUS_ONE, 4);
    assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous.clone()));
    assert_eq!(game.pt(asp), Some(crate::pt!(8, 9)));
    assert!(game.get::<cards::Designations>(asp).is_some_and(|held| held.contains(MONSTROUS)));

    game.play([p1.activate_ability(asp.activated_ability())])?;
    assert!(
        game.last_rejection().is_none(),
        "701.37a: monstrosity has no use limit, so the second activation is legal and does nothing"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous));
    Ok(())
}
