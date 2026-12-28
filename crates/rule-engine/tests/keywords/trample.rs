use crate::GRAVEYARD;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn trample_assigns_excess_damage_to_the_defending_player() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([RUSH_OF_ADRENALINE]).mana_pool(mana![R]),
        P2.battlefield([RAGING_GOBLIN]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [rush] = game.player(p1).cards_in(HAND).exactly::<1>(RUSH_OF_ADRENALINE)?;
    let [goblin] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
    game.play([
        p1.cast(rush).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(goblin, bears)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.life(p2), 17);
    assert!(game.moved(goblin).to(GRAVEYARD).of(p2));
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
    Ok(())
}

#[test]
fn trample_with_no_blockers_left_assigns_all_damage_to_the_defending_player() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GARRUKS_COMPANION, MOUNTAIN]).hand([LIGHTNING_BOLT]),
        P2.battlefield([RAGING_GOBLIN]),
    ]);
    let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [goblin] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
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
        p2.declare_blockers([(goblin, companion)]).pass_priority(),
    ])?;
    game.play([
        p1.activate_ability(mountain.ability()).cast(bolt).targeting(goblin).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.life(p2), 17);
    assert!(game.moved(goblin).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn trample_assigns_excess_damage_past_two_blockers_to_the_defending_player() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::turns;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GARRUKS_COMPANION]),
        P2.battlefield([TYPHOID_RATS, TYPHOID_RATS]),
    ]);
    let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
    let [rats_1, rats_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TYPHOID_RATS)?;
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
        p2.declare_blockers([(rats_1, companion), (rats_2, companion)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;
    game.play([p1.assign_combat_damage([(rats_1.into(), 1), (rats_2.into(), 1), (p2.into(), 1)])])?;
    game.play([p1.pass_priority()])?;
    let [rats_1_buried, rats_2_buried] =
        game.player(p2).cards_in(GRAVEYARD).exactly::<2>(TYPHOID_RATS)?;
    game.play([p2.arrange_graveyard([rats_1_buried, rats_2_buried])])?;
    game.play([p2.pass_priority()])?;

    assert_eq!(game.player(p2).life(), 19);
    assert!(game.moved(rats_1).to(GRAVEYARD).of(p2));
    assert!(game.moved(rats_2).to(GRAVEYARD).of(p2));
    assert!(
        game.moved(companion).to(GRAVEYARD).of(p1),
        "704.5h: damage from a deathtouch source destroys it in the same state-based pass"
    );
    Ok(())
}

#[test]
#[ignore = "needs a blocker that can block an additional creature: 702.19b same-step damage"]
fn trample_counts_damage_from_another_creature_in_the_same_damage_step() -> TestResult {
    use crate::BATTLEFIELD;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RAGING_GOBLIN, GARRUKS_COMPANION]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [goblin] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
    let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([goblin, companion]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.declare_blockers([(bears, goblin), (bears, companion)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;
    game.play([p2.assign_combat_damage([(goblin.into(), 1), (companion.into(), 1)])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.life(p2), 18);
    Ok(())
}
