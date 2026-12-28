use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_into_the_flood_maw_without_promising_gift_returns_the_target_creature_to_hand()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(maw).decline()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(bears).to(HAND).of(p2));
    assert_eq!(game.player(p2).cards_in(BATTLEFIELD).count(), 0);
    assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
    Ok(())
}

#[test]
fn casting_into_the_flood_maw_promising_gift_creates_a_tapped_fish_for_the_chosen_opponent()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
        P2.battlefield([SOUL_WARDEN, GRIZZLY_BEARS]),
    ]);
    let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(maw).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    let [fish] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FISH_TOKEN)?;
    assert!(
        game.has::<cards::Tapped>(fish),
        "702.174f: the Fish enters tapped"
    );
    assert_eq!(game.life(p2), 21);
    assert!(game.moved(bears).to(HAND).of(p2));
    assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
    Ok(())
}

#[test]
fn promising_gift_to_a_warden_that_the_spell_bounces_still_gains_the_life() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
        P2.battlefield([SOUL_WARDEN]),
    ]);
    let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
    let [warden] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SOUL_WARDEN)?;
    game.play([p1.cast(maw).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(warden)])?;
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert_eq!(game.life(p2), 21);
    assert!(game.moved(warden).to(HAND).of(p2));
    Ok(())
}

#[test]
fn casting_into_the_flood_maw_in_a_three_player_game_gifts_the_chosen_opponent() -> TestResult {
    let (mut game, [p1, p2, p3]) = MockGame::builder().players([
        P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
        P2.battlefield([GRIZZLY_BEARS]),
        P3,
    ]);
    let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(maw).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.act(p1, actions::Action::Choose(vec![p3.into()]))?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(bears).to(HAND).of(p2));
    game.player(p3).cards_in(BATTLEFIELD).exactly::<1>(FISH_TOKEN)?;
    assert_eq!(game.player(p2).cards_in(BATTLEFIELD).count(), 0);
    assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
    Ok(())
}

#[test]
#[ignore = "known bug: Into the Flood Maw's target filter is the wider gift filter, so a noncreature permanent can be targeted without promising the gift; expected: 702.174b/m target a creature unless the gift was promised, then a nonland permanent; fix: branch-aware target asking in r601_2c or a conditional filter atom in the pick program"]
fn casting_into_the_flood_maw_without_gift_cannot_target_an_artifact() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
        P2.battlefield([ORNITHOPTER]),
    ]);
    let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
    let [ornithopter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    game.play([p1.cast(maw).decline()])?;
    game.play([TestPlayerActions::of(p1).targeting(ornithopter)])?;
    assert!(
        game.last_rejection().is_some(),
        "702.174m: without the gift, only a creature can be targeted"
    );
    Ok(())
}
