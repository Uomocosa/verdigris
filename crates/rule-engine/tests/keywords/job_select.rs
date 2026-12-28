use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn job_select_creates_a_hero_token_and_attaches_the_equipment_to_it() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([WARRIORS_SWORD]).mana_pool(mana![3, R]), P2]);
    let [sword] = game.player(p1).cards_in(HAND).exactly::<1>(WARRIORS_SWORD)?;

    game.play([p1.cast(sword).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HERO_TOKEN)?;
    let [sword] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WARRIORS_SWORD)?;
    assert_eq!(
        game.get::<cards::Enchanting>(sword),
        Some(cards::Enchanting(*hero))
    );
    assert_eq!(game.pt(hero), Some(crate::pt!(4, 3)));
    Ok(())
}
