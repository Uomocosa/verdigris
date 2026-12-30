use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, LIBRARY};

#[test]
fn casting_candy_grapple_bargained_by_sacrificing_an_artifact_gives_minus_five_minus_five()
-> TestResult {
    const FROST_GIANT: Card = Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER, GRIZZLY_BEARS]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
        P2.battlefield([FROST_GIANT]),
    ]);
    let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
    let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    game.play([p1.cast(candy_grapple).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    assert!(
        game.last_rejection().is_some(),
        "702.166a: a nontoken creature is no bargain"
    );
    game.play([p1.sacrifice([ornithopter])])?;
    assert!(game.moved(ornithopter).to(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![]);
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
    game.tick();
    game.tick();
    game.expect([
        P1.battlefield([GRIZZLY_BEARS]).graveyard([ORNITHOPTER, CANDY_GRAPPLE]),
        P2.empty_battlefield().graveyard([FROST_GIANT]),
    ])?;
    Ok(())
}

#[test]
fn casting_candy_grapple_without_bargain_gives_minus_three_minus_three() -> TestResult {
    const FROST_GIANT: Card = Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
        P2.battlefield([FROST_GIANT]),
    ]);
    let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
    let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    game.play([p1.cast(candy_grapple).decline()])?;
    game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.card(ornithopter).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.pt(frost_giant), Some(crate::pt!(1, 1)));
    assert!(game.card(frost_giant).is_in(BATTLEFIELD).of(p2));
    Ok(())
}

#[test]
fn casting_candy_grapple_bargained_by_sacrificing_a_token_gives_minus_five_minus_five() -> TestResult
{
    const FROST_GIANT: Card = Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([DECAYED_ZOMBIE_TOKEN]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
        P2.battlefield([FROST_GIANT]),
    ]);
    let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
    let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
    let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    game.play([p1.cast(candy_grapple).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
    game.play([p1.sacrifice([token])])?;
    assert!(
        game.last_rejection().is_none(),
        "702.166a: a token is a bargain: {:?}",
        game.last_rejection()
    );
    assert!(!game.card(token).is_in(BATTLEFIELD).of(p1));
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn casting_candy_grapple_bargained_by_sacrificing_an_enchantment_gives_minus_five_minus_five()
-> TestResult {
    const FROST_GIANT: Card = Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ENCHANTRESS_PRESENCE]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
        P2.battlefield([FROST_GIANT]),
    ]);
    let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
    let [enchantment] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ENCHANTRESS_PRESENCE)?;
    let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    game.play([p1.cast(candy_grapple).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
    game.play([p1.sacrifice([enchantment])])?;
    assert!(
        game.last_rejection().is_none(),
        "702.166a: an enchantment is a bargain: {:?}",
        game.last_rejection()
    );
    assert!(!game.card(enchantment).is_in(BATTLEFIELD).of(p1));
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn sacrificing_perilous_myr_for_bargain_puts_its_dies_trigger_on_the_stack_after_the_spell_is_cast()
-> TestResult {
    const FROST_GIANT: Card = Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
    const MONASTERY_SWIFTSPEAR: Card =
        Card::from_reference(magic_vocabulary::testing::MONASTERY_SWIFTSPEAR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([PERILOUS_MYR, MONASTERY_SWIFTSPEAR])
            .hand([CANDY_GRAPPLE])
            .mana_pool(mana![1, B]),
        P2.battlefield([FROST_GIANT]),
    ]);
    let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
    let [perilous_myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
    let [swiftspear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
    let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    game.play([p1.cast(candy_grapple).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
    game.play([p1.sacrifice([perilous_myr])])?;
    assert!(
        game.moved(perilous_myr).to(GRAVEYARD).of(p1),
        "601.2h: the sacrifice is paid as a cost while the spell is still on the stack"
    );
    assert!(game.stack().has(CANDY_GRAPPLE));
    assert!(game.card(frost_giant).is_in(BATTLEFIELD).of(p2));
    let sources = game.trigger_sources();
    assert!(
        sources.contains(&perilous_myr.into()),
        "dies trigger queued: {sources:?}"
    );
    assert!(
        sources.contains(&swiftspear.into()),
        "cast trigger queued: {sources:?}"
    );
    game.play([p1.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    for _ in 0..10 {
        if game.stack().count() == 0 && game.trigger_sources().is_empty() {
            break;
        }
        game.pass_priority_all()?;
        game.tick();
    }
    game.tick();
    game.tick();
    assert_eq!(game.life(p2), 18);
    assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
    assert!(game.player(p2).cards_in(GRAVEYARD).has(FROST_GIANT));
    Ok(())
}

#[test]
fn casting_brave_the_wilds_bargained_asks_for_a_land_target_and_animates_it() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST, ORNITHOPTER])
            .hand([BRAVE_THE_WILDS])
            .library([FOREST])
            .mana_pool(mana![G]),
        P2,
    ]);
    let [brave] = game.player(p1).cards_in(HAND).exactly::<1>(BRAVE_THE_WILDS)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [forest_in_library] = game.player(p1).cards_in(LIBRARY).exactly::<1>(FOREST)?;
    let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    game.play([p1.cast(brave).accept()])?;
    assert_eq!(
        game.target_choice(),
        Some(pick(1).from([forest.into()])),
        "702.166d: bargained asks for the land target"
    );
    game.play([TestPlayerActions::of(p1).targeting(forest)])?;
    game.play([p1.sacrifice([ornithopter])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..20 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.act(p1, actions::Action::Choose(vec![forest_in_library.into()]))?;
    assert!(
        game.last_rejection().is_none(),
        "search pick: {:?}",
        game.last_rejection()
    );
    game.tick();
    game.tick();
    assert!(game.has::<cards::Creature>(forest));
    assert_eq!(game.pt(forest), Some(crate::pt!(3, 3)));
    assert!(game.card(forest).is_in(BATTLEFIELD).of(p1));
    game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    Ok(())
}

#[test]
fn casting_brave_the_wilds_without_bargain_has_no_target_and_searches() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([BRAVE_THE_WILDS]).library([FOREST]).mana_pool(mana![G]),
        P2,
    ]);
    let [brave] = game.player(p1).cards_in(HAND).exactly::<1>(BRAVE_THE_WILDS)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [forest_in_library] = game.player(p1).cards_in(LIBRARY).exactly::<1>(FOREST)?;
    game.play([p1.cast(brave).decline()])?;
    assert_eq!(
        game.target_choice(),
        None,
        "702.166d: unbargained, the spell is cast as if it did not have that target"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..20 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.act(p1, actions::Action::Choose(vec![forest_in_library.into()]))?;
    assert!(
        game.last_rejection().is_none(),
        "search pick: {:?}",
        game.last_rejection()
    );
    game.tick();
    game.tick();
    assert_eq!(game.pt(forest), None);
    assert!(game.card(forest).is_in(BATTLEFIELD).of(p1));
    game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    Ok(())
}
