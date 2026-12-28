use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn living_weapon_creates_a_germ_and_attaches_the_equipment() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([FLAYER_HUSK]).mana_pool(mana![1]), P2]);
    let [flayer_husk] = game.player(p1).cards_in(HAND).exactly::<1>(FLAYER_HUSK)?;

    game.play([p1.cast(flayer_husk).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let [germ] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PHYREXIAN_GERM_TOKEN)?;
    let [husk] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLAYER_HUSK)?;
    assert_eq!(
        game.get::<cards::Enchanting>(husk),
        Some(cards::Enchanting(*germ))
    );
    assert_eq!(game.pt(germ), Some(crate::pt!(1, 1)));
    Ok(())
}
