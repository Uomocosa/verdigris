#[cfg(test)]
use crate::BATTLEFIELD;
use crate::HAND;
use crate::mana;
use crate::pt;
use crate::testing::*;

#[test]
fn prowess_pumps_until_end_of_turn_when_its_controller_casts_a_noncreature_spell() -> TestResult {
    const MONASTERY_SWIFTSPEAR: Card =
        Card::from_reference(magic_vocabulary::testing::MONASTERY_SWIFTSPEAR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MONASTERY_SWIFTSPEAR])
            .hand([LIGHTNING_BOLT, GRIZZLY_BEARS, NYXBORN_WOLF])
            .mana_pool(mana![R, 1, G, 4, G]),
        P2.battlefield([GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [swiftspear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [my_bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(bolt).targeting(their_bears)])?;
    assert_eq!(game.trigger_sources().len(), 1);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    game.play([p1.cast(my_bears)])?;
    assert_eq!(game.trigger_sources().len(), 0);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));

    let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
    let bestow = magic_vocabulary::terms::CastForm::Bestowed(magic_vocabulary::terms::KeywordId(
        "702.103a/bestow",
    ));
    game.play([p1.cast_in_form(wolf, bestow).targeting(swiftspear)])?;
    assert_eq!(
        game.trigger_sources().len(),
        1,
        "702.103b: a spell cast bestowed is an Aura spell, not a creature spell, so prowess triggers"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert_eq!(
        game.pt(swiftspear),
        Some(pt!(3, 4)),
        "the bestowed cast's prowess pump (the wolf itself has not resolved yet)"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    game.play([p1.end_turn()])?;
    let [opponent_bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p2.cast(opponent_bolt).targeting(p1)])?;
    assert_eq!(game.trigger_sources().len(), 0);
    assert_eq!(
        game.pt(swiftspear),
        Some(pt!(6, 5)),
        "both prowess pumps plus the wolf's enchanted-creature bonus"
    );

    game.play([p2.end_turn(), p1.end_turn()])?;
    assert_eq!(game.pt(swiftspear), Some(pt!(4, 3)));
    Ok(())
}
