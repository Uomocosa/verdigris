use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
#[cfg(test)]
use bevy::prelude::Entity;

#[test]
fn forked_branch_garami_returns_a_spirit_card_twice() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([FORKED_BRANCH_GARAMI])
            .graveyard([SPIRIT_OF_THE_LABYRINTH, DISOWNED_ANCESTOR]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [garami] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FORKED_BRANCH_GARAMI)?;
    let [labyrinth] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SPIRIT_OF_THE_LABYRINTH)?;
    let [ancestor] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DISOWNED_ANCESTOR)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.tick();
    game.play([
        p1.arrange_graveyard([labyrinth, ancestor]),
        p2.cast(murder).targeting(garami).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(garami).to(GRAVEYARD).of(p1));
    let instances: Vec<Entity> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        2,
        "603.3b: two soulshift triggers to order"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    let expected = pick(1).from([*labyrinth, *ancestor]);
    assert_eq!(
        game.target_choice(),
        Some(expected.clone()),
        "702.46a: only a Spirit card with mana value 4 or less is a legal target; Garami itself has mana value 5"
    );
    game.play([TestPlayerActions::of(p1).targeting(labyrinth)])?;
    assert_eq!(game.target_choice(), Some(expected));
    game.play([TestPlayerActions::of(p1).targeting(ancestor)])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.accept()])?;
    assert!(game.player(p1).cards_in(HAND).has(SPIRIT_OF_THE_LABYRINTH));
    assert!(game.player(p1).cards_in(HAND).has(DISOWNED_ANCESTOR));
    Ok(())
}

#[test]
fn both_soulshifts_targeting_one_spirit_return_it_only_once() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([FORKED_BRANCH_GARAMI]).graveyard([SPIRIT_OF_THE_LABYRINTH]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [garami] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FORKED_BRANCH_GARAMI)?;
    let [spirit] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SPIRIT_OF_THE_LABYRINTH)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(garami).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(garami).to(GRAVEYARD).of(p1));
    let instances: Vec<Entity> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        2,
        "702.46b: two soulshift triggers to order"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    let expected = pick(1).from([*spirit]);
    assert_eq!(game.target_choice(), Some(expected.clone()));
    game.play([TestPlayerActions::of(p1).targeting(spirit)])?;
    assert_eq!(game.target_choice(), Some(expected));
    game.play([TestPlayerActions::of(p1).targeting(spirit)])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(game.player(p1).cards_in(HAND).has(SPIRIT_OF_THE_LABYRINTH));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SPIRIT_OF_THE_LABYRINTH));
    Ok(())
}
