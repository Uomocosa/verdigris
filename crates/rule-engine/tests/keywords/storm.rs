use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn storm_copies_empty_the_warrens_for_each_spell_cast_before_it_this_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT, EMPTY_THE_WARRENS]).mana_pool(mana![R, R, 3, R]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [first, second] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
    let [warrens] = game.player(p1).cards_in(HAND).exactly::<1>(EMPTY_THE_WARRENS)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([
        p1.cast(first).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.cast(second).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 14);

    game.play([p1.cast(warrens).pass_priority()])?;
    let [warrens_on_stack] = game.stack().exactly::<1>(EMPTY_THE_WARRENS)?;
    game.play([
        p2.cast(cancel).targeting(warrens_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_a, _b, _c, _d] = game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(GOBLIN_TOKEN)?;
    assert_eq!(game.life(p2), 14);
    Ok(())
}
