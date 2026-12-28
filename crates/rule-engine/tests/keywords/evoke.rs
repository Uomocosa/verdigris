use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, ORDER_TRIGGERS};

#[test]
fn casting_mulldrifter_for_its_evoke_cost_sacrifices_it_when_it_enters() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([MULLDRIFTER]).mana_pool(mana![2, U]), P2]);
    let [mulldrifter] = game.player(p1).cards_in(HAND).exactly::<1>(MULLDRIFTER)?;
    game.play([p1.cast(mulldrifter).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "accepting evoke");
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to be asked to order their triggers");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    let instances: Vec<_> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2);
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    assert!(game.moved(mulldrifter).to(GRAVEYARD).of(p1));
    game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(MULLDRIFTER)?;
    Ok(())
}

#[test]
fn casting_mulldrifter_for_its_mana_cost_keeps_it_on_the_battlefield() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([P1.hand([MULLDRIFTER]).mana_pool(mana![4, U]), P2]);
    let [mulldrifter] = game.player(p1).cards_in(HAND).exactly::<1>(MULLDRIFTER)?;
    game.play([p1.cast(mulldrifter).decline()])?;
    game.tick();
    game.tick();
    assert_eq!(game.last_rejection(), None, "declining evoke");
    assert_eq!(game.mana_pool(p1), mana![]);
    for _ in 0..10 {
        if game.player(p1).cards_in(BATTLEFIELD).has(MULLDRIFTER)
            && game.trigger_sources().is_empty()
            && !game.stack().has(MULLDRIFTER)
        {
            break;
        }
        game.pass_priority()?;
    }
    game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MULLDRIFTER)?;
    Ok(())
}
