use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn ward_counters_an_opponents_spell_unless_that_player_pays() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TOMAKUL_HONOR_GUARD, FOREST]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [tomakul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOMAKUL_HONOR_GUARD)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.pass_priority(), p2.cast(bolt).targeting(tomakul)])?;
    assert!(game.stack().has_trigger(TOMAKUL_HONOR_GUARD.trigger()));
    assert_eq!(game.stack().count(), 2);

    game.play([p2.pass_priority(), p1.pass_priority()])?;

    assert!(
        game.pending_choice().is_none(),
        "608.2d: only P2 can pay, and P2 has no mana source"
    );
    assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
    assert!(game.card(tomakul).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.life(p1), 20);
    assert!(!game.is_tapped(forest));
    Ok(())
}
#[test]
fn ward_resolves_the_spell_when_that_player_pays() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TOMAKUL_HONOR_GUARD]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([FOREST, FOREST]),
    ]);
    let [tomakul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOMAKUL_HONOR_GUARD)?;
    let [forest_one, forest_two] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.pass_priority(), p2.cast(bolt).targeting(tomakul)])?;
    assert!(game.stack().has_trigger(TOMAKUL_HONOR_GUARD.trigger()));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p2.accept()])?;
    assert_eq!(game.mana_pool(p2), cards::ManaPool::EMPTY);
    assert!(!game.is_tapped(forest_one));

    game.play([p2.activate_ability(forest_one.ability())])?;
    game.play([p2.activate_ability(forest_two.ability())])?;
    assert!(game.is_tapped(forest_one));
    assert!(game.is_tapped(forest_two));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(tomakul).to(GRAVEYARD).of(p1));
    assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
    Ok(())
}
#[test]
fn disguise_ward_counters_an_opponents_bolt_unless_that_player_pays() -> TestResult {
    let disguise =
        vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.168a/disguise"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([
        p1.cast_in_form(alley, disguise).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );

    game.play([p1.pass_priority(), p2.cast(bolt).targeting(on_battlefield)])?;
    assert_eq!(
        game.stack().count(),
        2,
        "702.21a: the listed ward triggered on the face-down permanent"
    );

    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "608.2d: P2 has no mana source to pay {{2}}"
    );
    assert!(
        game.moved(bolt).to(GRAVEYARD).of(p2),
        "the Bolt was countered"
    );
    assert!(
        game.player(p1).cards_in(BATTLEFIELD).has(ALLEY_ASSAILANT),
        "Alley Assailant survives face down"
    );
    assert_eq!(game.life(p1), 20, "no damage was dealt");
    Ok(())
}
#[test]
fn disguise_ward_resolves_the_bolt_when_that_player_pays() -> TestResult {
    let disguise =
        vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.168a/disguise"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([FOREST, FOREST]),
    ]);
    let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [forest_one, forest_two] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
    game.play([
        p1.cast_in_form(alley, disguise).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );

    game.play([p1.pass_priority(), p2.cast(bolt).targeting(on_battlefield)])?;
    assert_eq!(game.stack().count(), 2, "702.21a: ward triggered");
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p2.accept()])?;
    assert_eq!(game.mana_pool(p2), cards::ManaPool::EMPTY);
    assert!(!game.is_tapped(forest_one));

    game.play([p2.activate_ability(forest_one.ability())])?;
    game.play([p2.activate_ability(forest_two.ability())])?;
    assert!(game.is_tapped(forest_one));
    assert!(game.is_tapped(forest_two));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.player(p1).cards_in(GRAVEYARD).has(ALLEY_ASSAILANT),
        "the paid-for Bolt resolves and kills the 2/2"
    );
    assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
    assert_eq!(
        game.life(p1),
        20,
        "the Bolt targeted the creature, not its controller"
    );
    Ok(())
}
