use crate::actions;
use crate::cards;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};
use crate::{card, cost, pt};
use bevy::prelude::Entity;
use magic_vocabulary::ZOMBIE;
use magic_vocabulary::keywords::unearth;
use magic_vocabulary::terms;

const DREGSCAPE_ZOMBIE: Card = Card {
    name: TestCardName("Dregscape Zombie"),
    definition: || {
        card! {
            cards::creature("Dregscape Zombie", cost![1, B], pt!(2, 1)).subtype(ZOMBIE);
            unearth(cost![B]),
        }
    },
};

#[test]
fn unearth_returns_a_graveyard_creature_with_haste_and_exiles_it_at_the_next_end_step() -> TestResult
{
    let (mut game, [p1, p2]) =
        MockGame::new([P1.graveyard([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
    let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.play([p1.activate_ability(zombie.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.last_rejection().is_none());
    assert!(game.moved(zombie).to(BATTLEFIELD).of(p1));
    let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([returned]),
    ])?;
    assert!(game.is_attacking(returned));
    let delayed = game.with_query::<&stack::DelayedTrigger, _>(|found| {
        found
            .iter()
            .map(|trigger| (trigger.controller, trigger.objects.clone()))
            .collect::<Vec<_>>()
    });
    assert_eq!(delayed, [(p1.id, vec![Entity::from(returned)])]);

    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    game.pass_priority()?;
    assert!(
        game.trigger_sources().contains(&zombie.into()),
        "603.7e: the delayed trigger's source is the same as the source of the unearth ability, the card in the graveyard"
    );
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(game.moved(returned).to(EXILE).of(p1));
    Ok(())
}

#[test]
fn unearth_exiles_a_returned_creature_destroyed_before_the_end_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([DREGSCAPE_ZOMBIE]).hand([MURDER]).mana_pool(mana![B, 1, B, B]),
        P2,
    ]);
    let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;
    let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([p1.activate_ability(zombie.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.play([
        p1.cast(murder).targeting(returned).pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.moved(returned).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(DREGSCAPE_ZOMBIE));
    Ok(())
}

#[test]
fn unearth_exiles_a_returned_creature_bounced_before_the_end_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([DREGSCAPE_ZOMBIE]).hand([UNSUMMON]).mana_pool(mana![B, U]),
        P2,
    ]);
    let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;
    let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;

    game.play([p1.activate_ability(zombie.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.play([
        p1.cast(unsummon).targeting(returned).pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.moved(returned).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(HAND).has_no(DREGSCAPE_ZOMBIE));
    Ok(())
}

#[test]
fn unearth_cannot_be_activated_from_the_battlefield() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.battlefield([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
    let [zombie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: zombie.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: zombie.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}

#[test]
fn unearth_cannot_be_activated_at_instant_speed() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::builder()
        .turn(1, turns::Step::DeclareAttackers)
        .players([P1.graveyard([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
    let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: zombie.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: zombie.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}
