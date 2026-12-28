use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::prelude::*;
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
    game.expect([
        P1.empty_battlefield().graveyard([INTO_THE_FLOOD_MAW]),
        P2.hand([GRIZZLY_BEARS]).empty_battlefield(),
    ])?;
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
    game.expect([
        P1.empty_battlefield(),
        P2.life(21).hand([GRIZZLY_BEARS]).battlefield([SOUL_WARDEN, FISH_TOKEN]),
    ])?;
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
    game.expect([P2.life(21).hand([SOUL_WARDEN]).battlefield([FISH_TOKEN])])?;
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
    game.expect([
        P1.empty_battlefield(),
        P2.hand([GRIZZLY_BEARS]).empty_battlefield(),
        P3.battlefield([FISH_TOKEN]),
    ])?;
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

const GIFT_TWO: Card = Card {
    name: TestCardName("Gift Two"),
    definition: || {
        cards::sorcery("Gift Two", cost![B])
            .keyword(vocabulary::keywords::gift(vocabulary::keywords::a_card()))
            .spell(
                vocabulary::card_text::destroy(vocabulary::card_text::target(
                    1,
                    vocabulary::card_text::creature(),
                ))
                .then(|_| {
                    vocabulary::card_text::destroy(
                        vocabulary::card_text::target(1, vocabulary::card_text::land())
                            .only_if(vocabulary::keywords::was_gift_promised()),
                    )
                }),
            )
    },
};

#[test]
#[ignore = "known bug: a spell with two different targets and a cost that asks a choice never asks its second target: after the first target, take_the_chosen_targets goes to the cost choice and skips ask_next_target, and the spell is cast without the gift-only land; expected: 601.2c announces a choice \"for each target the spell requires\" and 702.174m \"the spell’s controller chooses those targets only if the gift was promised\"; fix: ask the next target before the cost choice in take_the_chosen_targets"]
fn gift_spell_with_a_gift_only_second_target_asks_both_targets() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GIFT_TWO]).mana_pool(mana![B]),
        P2.battlefield([GRIZZLY_BEARS, FOREST]),
    ]);
    let [gift_two] = game.player(p1).cards_in(HAND).exactly::<1>(GIFT_TWO)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast(gift_two).accept()])?;
    for _ in 0..10 {
        for _ in 0..12 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        let Some(choice) = game.pending_choice().map(|choice| format!("{choice:?}")) else {
            break;
        };
        if choice.contains("CardType(Land)") {
            game.play([TestPlayerActions::of(p1).targeting(forest)])?;
        } else if choice.contains("CardType(Creature)") {
            game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        } else if choice.contains("Opponents") {
            game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        } else {
            game.play([p1.accept()])?;
        }
    }
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..12 {
        game.tick();
    }
    assert!(
        game.moved(bears).to(GRAVEYARD).of(p2),
        "the creature target is destroyed"
    );
    assert!(
        game.moved(forest).to(GRAVEYARD).of(p2),
        "702.174m: the gift-only land target is asked and destroyed"
    );
    Ok(())
}
