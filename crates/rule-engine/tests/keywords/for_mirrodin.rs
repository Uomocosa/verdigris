use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn for_mirrodin_creates_a_rebel_and_attaches_the_equipment() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([BARBED_BATTERFIST]).mana_pool(mana![1, R]), P2]);
    let [barbed_batterfist] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_BATTERFIST)?;

    game.play([
        p1.cast(barbed_batterfist).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let [rebel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(REBEL_TOKEN)?;
    let [batterfist] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BARBED_BATTERFIST)?;
    assert_eq!(
        game.get::<cards::Enchanting>(batterfist),
        Some(cards::Enchanting(*rebel))
    );
    assert_eq!(game.pt(rebel), Some(crate::pt!(3, 1)));
    Ok(())
}
