use crate::BATTLEFIELD;
use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_lightkeeper_of_emeria_kicked_twice_gains_four_life() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTKEEPER_OF_EMERIA]).mana_pool(mana![3, W, W, W]),
        P2,
    ]);
    let [keeper] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTKEEPER_OF_EMERIA)?;
    game.play([p1.cast(keeper).accept()])?;
    game.play([p1.accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LIGHTKEEPER_OF_EMERIA)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p1), 24);
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
