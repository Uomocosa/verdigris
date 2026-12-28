use crate::HAND;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn stinkweed_imp_destroys_the_creature_it_damages_in_combat() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([STINKWEED_IMP]),
        P2.battlefield([WIND_DRAKE]),
    ]);
    let [imp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(STINKWEED_IMP)?;
    let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([imp]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(drake, imp)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(drake).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn deathtouch_assigns_one_damage_to_a_blocker_and_tramples_the_rest() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GARRUKS_COMPANION]).hand([BLADEBRAND]).mana_pool(mana![1, B]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bladebrand] = game.player(p1).cards_in(HAND).exactly::<1>(BLADEBRAND)?;
    game.play([
        p1.cast(bladebrand).targeting(companion).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([companion]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.declare_blockers([(bears, companion)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.damage(bears), 1);
    assert_eq!(game.life(p2), 18);
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn unblocked_deathtouch_attacker_still_deals_combat_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TYPHOID_RATS]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rats]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.player(p2).life(), 19);
    Ok(())
}

#[test]
fn deathtouch_damage_does_not_destroy_indestructible() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TYPHOID_RATS]),
        P2.battlefield([DARKSTEEL_MYR]),
    ]);
    let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
    let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rats]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(myr, rats)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.card(rats).is_in(BATTLEFIELD).of(p1));
    assert!(game.card(myr).is_in(BATTLEFIELD).of(p2));
    Ok(())
}

#[test]
fn non_deathtouch_damage_does_not_destroy_a_two_two() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WALKING_CORPSE]),
        P2.battlefield([GRIZZLY_BEARS, FOREST]).hand([GIANT_GROWTH]),
    ]);
    let [corpse] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([corpse]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(bears, corpse)])])?;
    game.play([
        p2.activate_ability(forest.ability()).cast(growth).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
    assert!(game.moved(corpse).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn deathtouch_from_a_dead_source_uses_last_known_information() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([PERILOUS_MYR]).hand([BLADEBRAND]).mana_pool(mana![1, B]),
        P2.battlefield([GIANT_SPIDER]).hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
    let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
    let [bladebrand] = game.player(p1).cards_in(HAND).exactly::<1>(BLADEBRAND)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([
        p1.cast(bladebrand).targeting(myr).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(myr).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(myr).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority()])?;
    assert_eq!(
        game.target_choice(),
        Some(pick(1).from([spider.into(), *p1, *p2]))
    );
    game.play([TestPlayerActions::of(p1).targeting(spider)])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(game.moved(spider).to(GRAVEYARD).of(p2));

    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([PERILOUS_MYR]),
        P2.active().battlefield([GIANT_SPIDER]).hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
    let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(myr).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(myr).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority()])?;
    assert_eq!(
        game.target_choice(),
        Some(pick(1).from([spider.into(), *p1, *p2]))
    );
    game.play([TestPlayerActions::of(p1).targeting(spider)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.card(spider).is_in(BATTLEFIELD).of(p2));
    assert_eq!(game.damage(spider), 2);
    Ok(())
}
