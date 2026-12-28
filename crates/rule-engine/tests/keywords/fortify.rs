use crate::BATTLEFIELD;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn fortify_attaches_the_fortification_to_the_target_land_you_control() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_FORTIFICATION, MOUNTAIN]).mana_pool(mana![3]),
        P2,
    ]);
    let [fortification] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_FORTIFICATION)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;

    game.play([p1.activate_ability(fortification.activated_ability()).targeting(mountain)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.last_rejection().is_none());
    assert!(game.card(fortification).is_in(BATTLEFIELD).of(p1));
    assert_eq!(
        game.get::<cards::Enchanting>(fortification),
        Some(cards::Enchanting(*mountain))
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
