use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, ORDER_TRIGGERS};

#[test]
fn casting_gary_clone_with_squad_paid_twice_creates_two_copy_tokens() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_CLONE]).mana_pool(mana![5, W]), P2]);
    let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CLONE)?;
    game.play([p1.cast(gary).accept()])?;
    game.play([p1.accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_CLONE)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GARY_CLONE)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn multiple_instances_of_squad_each_pay_separately() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_CLONE]).mana_pool(mana![6, W]), P2]);
    let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CLONE)?;
    game.play([p1.cast(gary).accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_CLONE)?;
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
    game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GARY_CLONE)?;
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
