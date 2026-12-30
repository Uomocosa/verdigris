use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::events;
use crate::prelude::*;
use crate::stack;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::{OX, RED, WARRIOR};

const DALKOVAN_PACKBEASTS: Card = Card {
    name: TestCardName("Dalkovan Packbeasts"),
    definition: || {
        card! {
            cards::creature("Dalkovan Packbeasts", cost![2, W], pt!(0, 4))
                .subtype(OX)
                .keyword(vigilance())
                .keyword(mobilize(3));
        }
    },
};

const WARRIOR_TOKEN: Card = Card {
    name: TestCardName("Warrior Token"),
    definition: || {
        magic_vocabulary::card_text::cards::token([RED]).creature(pt!(1, 1)).subtype(WARRIOR)
    },
};

#[test]
fn mobilize_creates_tapped_attacking_tokens_sacrificed_at_the_next_end_step() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([DALKOVAN_PACKBEASTS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand([REPLICATION_TECHNIQUE]),
        P2,
    ]);
    let [packbeasts] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DALKOVAN_PACKBEASTS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([packbeasts]),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [warrior_1, warrior_2, warrior_3] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(WARRIOR_TOKEN)?;
    for token in [warrior_1, warrior_2, warrior_3] {
        assert!(game.is_tapped(token));
        assert!(game.is_attacking(token));
    }
    assert_eq!(
        game.get::<cards::Attacking>(warrior_1).map(|attacking| *attacking),
        Some(p2.id),
        "508.4: the tokens attack the defending player"
    );
    let attacks = game
        .did_rows::<events::Attack>()
        .into_iter()
        .filter(|row| row.arg == *events::Attack::ATTACKER)
        .count();
    assert_eq!(attacks, 1);
    let delayed = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
    assert_eq!(delayed, 1);

    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);

    game.play([
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
    let [island_1, island_2, island_3, island_4, island_5] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<5>(ISLAND)?;
    game.play([p1
        .activate_ability(island_1.ability())
        .activate_ability(island_2.ability())
        .activate_ability(island_3.ability())
        .activate_ability(island_4.ability())
        .activate_ability(island_5.ability())
        .cast(technique)
        .targeting(warrior_1)
        .pass_priority()])?;
    game.play([p2.pass_priority(), p1.decline()])?;
    while game.stack().count() > 0 {
        game.pass_priority_all()?;
    }
    let warriors = game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(WARRIOR_TOKEN)?;
    let copy = warriors
        .iter()
        .find(|warrior| {
            ![warrior_1, warrior_2, warrior_3].iter().any(|original| **original == **warrior)
        })
        .copied()
        .expect("Replication Technique made one copy of a Warrior token");
    assert!(
        !game.is_tapped(copy),
        "707.2: the copy does not copy the status of the token, and its creation says nothing about tapping"
    );

    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has(WARRIOR_TOKEN));
    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&packbeasts.into()));
    game.play([p2.pass_priority(), p1.pass_priority()])?;

    let surviving = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WARRIOR_TOKEN)?;
    assert_eq!(surviving[0], copy, "only the copy survives the end step");
    let sacrifices: Vec<_> = game
        .did_rows::<events::Sacrifice>()
        .into_iter()
        .filter(|row| row.arg == *events::Sacrifice::PERMANENT)
        .collect();
    assert_eq!(sacrifices.len(), 3);
    for token in [warrior_1, warrior_2, warrior_3] {
        assert!(
            sacrifices.iter().any(|row| row.value == frogmyr::Value::Entity((*token).to_bits()))
        );
    }
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        0
    );
    Ok(())
}
