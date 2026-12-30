use crate::actions;
use crate::cards;
use crate::events;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn ninjutsu_returns_the_unblocked_attacker_and_the_ninja_deals_combat_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, ISLAND, ISLAND]).hand([NINJA_OF_THE_DEEP_HOURS]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;
    let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.assert_legal_actions_agree()?;
    game.play([p1.activate_ability(ninja.activated_ability())])?;
    assert!(
        game.pending_choice().is_some(),
        "702.49a: choosing the unblocked attacker to return is asked"
    );
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    game.tick();
    game.play([
        p1.activate_ability(island_1.ability()),
        p1.activate_ability(island_2.ability()),
    ])?;
    game.tick();
    game.tick();
    assert!(
        game.moved(bears).to(HAND).of(p1),
        "702.49a: the returned attacker is in its owner's hand"
    );
    assert!(game.is_tapped(island_1) && game.is_tapped(island_2));
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "702.49a: the {{1}}{{U}} ninjutsu cost was paid"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [ninja] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
    assert!(game.is_tapped(ninja), "702.49a: the ninja enters tapped");
    assert!(
        game.is_attacking(ninja),
        "702.49a: the ninja enters attacking"
    );
    assert_eq!(
        game.get::<cards::Attacking>(ninja).map(|attacking| *attacking),
        Some(p2.id),
        "702.49c: the ninja attacks the same player as the returned creature"
    );
    let attacks = game
        .did_rows::<events::Attack>()
        .into_iter()
        .filter(|row| row.arg == *events::Attack::ATTACKER)
        .count();
    assert_eq!(
        attacks, 1,
        "508.4: the ninja was never declared as an attacker, so no attacks trigger for it"
    );

    assert_eq!(
        game.life(p2),
        18,
        "702.49c: base 510.1b, the unblocked ninja deals its 2 combat damage to the defending player"
    );
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn ninjutsu_cannot_be_activated_before_blockers_are_declared() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([NINJA_OF_THE_DEEP_HOURS]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: ninja.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: ninja.into()
        }),
        "702.49c: before blockers are declared an attacking creature is neither blocked nor unblocked"
    );
    assert!(game.card(ninja).is_in(HAND).of(p1));
    assert!(game.is_attacking(bears));
    Ok(())
}

#[test]
fn ninjutsu_cannot_be_activated_with_only_a_blocked_attacker() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([NINJA_OF_THE_DEEP_HOURS]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
    let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(blocker, bears)])])?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: ninja.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: ninja.into()
        }),
        "702.49a: no unblocked attacking creature you control can be returned"
    );
    assert!(game.card(ninja).is_in(HAND).of(p1));
    assert!(game.is_attacking(bears));
    Ok(())
}
