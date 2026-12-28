use crate::HAND;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn casting_latchkey_faerie_for_its_prowl_cost_after_a_rogue_dealt_combat_damage_and_died()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MARCHESAS_EMISSARY, MOUNTAIN, ISLAND, ISLAND, ISLAND])
            .hand([LIGHTNING_BOLT, LATCHKEY_FAERIE]),
        P2,
    ]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [island1, island2, island3] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.play([p1
        .activate_ability(mountain.ability())
        .activate_ability(island1.ability())
        .activate_ability(island2.ability())
        .activate_ability(island3.ability())])?;
    game.play([
        p1.cast(bolt).targeting(emissary).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(emissary).to(GRAVEYARD).of(p1));
    let [bolt_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    let [emissary_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MARCHESAS_EMISSARY)?;
    game.play([p1.arrange_graveyard([bolt_buried, emissary_buried])])?;
    game.tick();
    game.assert_legal_actions_agree()?;
    game.play([p1.cast(faerie).accept()])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting prowl: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_latchkey_faerie_for_its_mana_cost_when_no_shared_type_dealt_combat_damage() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND, ISLAND]).hand([LATCHKEY_FAERIE]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [island1, island2, island3, island4] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(ISLAND)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 18);
    game.play([p1
        .activate_ability(island1.ability())
        .activate_ability(island2.ability())
        .activate_ability(island3.ability())
        .activate_ability(island4.ability())])?;
    game.play([p1.cast(faerie)])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.last_rejection(), None);
    assert_eq!(game.mana_pool(p1), mana![]);
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_latchkey_faerie_for_its_mana_cost_after_only_noncombat_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT, LATCHKEY_FAERIE]).mana_pool(mana![R, 3, U]),
        P2,
    ]);
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.play([p1.cast(faerie).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.last_rejection(), None);
    assert_eq!(game.mana_pool(p1), mana![]);
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_latchkey_faerie_for_its_mana_cost_when_the_damage_was_last_turn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MARCHESAS_EMISSARY, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand([LATCHKEY_FAERIE]),
        P2,
    ]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    let [island1, island2, island3, island4] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(ISLAND)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.play([
        p1.pass_to(turns::Step::Upkeep),
        p2.pass_to(turns::Step::Upkeep),
    ])?;
    game.play([
        p1.pass_to(turns::Step::Upkeep),
        p2.pass_to(turns::Step::Upkeep),
    ])?;
    game.play([
        p1.pass_to(turns::Step::PrecombatMain),
        p2.pass_to(turns::Step::PrecombatMain),
    ])?;
    game.play([p1
        .activate_ability(island1.ability())
        .activate_ability(island2.ability())
        .activate_ability(island3.ability())
        .activate_ability(island4.ability())])?;
    game.play([p1.cast(faerie).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.last_rejection(), None);
    assert_eq!(game.mana_pool(p1), mana![]);
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_latchkey_faerie_for_its_prowl_cost_after_a_changeling_dealt_combat_damage() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WOODLAND_CHANGELING, ISLAND, ISLAND, ISLAND]).hand([LATCHKEY_FAERIE]),
        P2,
    ]);
    let [changeling] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOODLAND_CHANGELING)?;
    let [island1, island2, island3] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([changeling]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 18);
    game.play([p1
        .activate_ability(island1.ability())
        .activate_ability(island2.ability())
        .activate_ability(island3.ability())])?;
    game.play([p1.cast(faerie).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting prowl: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    Ok(())
}

#[test]
fn casting_a_dinosaur_for_the_prowl_cost_granted_by_hunting_velociraptor() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            HUNTING_VELOCIRAPTOR,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            FOREST,
            FOREST,
            FOREST,
        ])
        .hand([COLOSSAL_DREADMAW]),
        P2,
    ]);
    let [velociraptor] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUNTING_VELOCIRAPTOR)?;
    let [mountain1, mountain2, mountain3] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
    let [dreadmaw] = game.player(p1).cards_in(HAND).exactly::<1>(COLOSSAL_DREADMAW)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([velociraptor]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 17);
    game.play([p1
        .activate_ability(mountain1.ability())
        .activate_ability(mountain2.ability())
        .activate_ability(mountain3.ability())])?;
    game.play([p1.cast(dreadmaw).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting the granted prowl cost: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(COLOSSAL_DREADMAW)?;
    Ok(())
}

#[test]
fn casting_latchkey_faerie_for_its_prowl_cost_in_a_three_player_game() -> TestResult {
    let (mut game, [p1, p2, p3]) =
        MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
            P1.battlefield([MARCHESAS_EMISSARY, ISLAND, ISLAND, ISLAND]).hand([LATCHKEY_FAERIE]),
            P2,
            P3,
        ]);
    let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
    let [island1, island2, island3] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
    let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
    game.play([
        p1.pass_to(turns::Step::BeginningOfCombat),
        p2.pass_to(turns::Step::BeginningOfCombat),
        p3.pass_to(turns::Step::BeginningOfCombat),
    ])?;
    game.play([p1.choose_defending_player(p3)])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([emissary]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
        p3.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p3), 17);
    assert_eq!(game.life(p2), 20);
    game.play([p1
        .activate_ability(island1.ability())
        .activate_ability(island2.ability())
        .activate_ability(island3.ability())])?;
    game.play([p1.cast(faerie).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting prowl: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
    Ok(())
}
