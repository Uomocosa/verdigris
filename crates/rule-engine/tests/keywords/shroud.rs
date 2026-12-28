use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn a_creature_with_shroud_cannot_be_targeted_by_its_controller() -> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([
        P1.hand([GIANT_GROWTH]).mana_pool(mana![G]).battlefield([HUMBLE_BUDOKA]),
        P2,
    ]);
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    let [budoka] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMBLE_BUDOKA)?;

    let err = game.play([p1.cast(growth).targeting(budoka)]).unwrap_err();
    let [growth_back] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::NoLegalTargets {
            spell: growth_back.into()
        })
    );
    assert!(game.moved(growth).to(HAND).of(p1));
    Ok(())
}
#[test]
fn an_opponent_cannot_target_a_creature_with_shroud() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([HUMBLE_BUDOKA, GRIZZLY_BEARS]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [budoka] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMBLE_BUDOKA)?;

    let err = game.play([p1.pass_priority(), p2.cast(bolt).targeting(budoka)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p2.id,
            why: actions::ChoiceWhy::NotAllowed(budoka.into())
        })
    );
    Ok(())
}
