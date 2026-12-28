use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn casting_join_the_maestros_with_casualty_copies_the_spell() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
        P2,
    ]);
    let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(join).accept()])?;
    game.play([p1.sacrifice([bears])])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![]);
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.expect([P1
        .battlefield([OGRE_WARRIOR_TOKEN, OGRE_WARRIOR_TOKEN])
        .graveyard([GRIZZLY_BEARS, JOIN_THE_MAESTROS])
        .mana_pool(cards::ManaPool::EMPTY)])?;
    Ok(())
}

#[test]
fn casting_join_the_maestros_without_casualty_is_not_copied() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
        P2,
    ]);
    let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
    let [_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(join).decline()])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.expect([P1.battlefield([GRIZZLY_BEARS, OGRE_WARRIOR_TOKEN])])?;
    Ok(())
}

#[test]
fn multiple_instances_of_casualty_each_pay_separately() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([GARY_MAESTRO]).mana_pool(mana![4, B]),
        P2,
    ]);
    let [maestro] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_MAESTRO)?;
    let [bear_one, bear_two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([p1.cast(maestro).accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.sacrifice([bear_one])])?;
    assert!(game.moved(bear_one).to(GRAVEYARD).of(p1));
    assert!(game.card(bear_two).is_in(BATTLEFIELD).of(p1));
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_one, _two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
    Ok(())
}

#[test]
fn casualty_rejects_a_creature_with_power_less_than_two() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER, GRIZZLY_BEARS])
            .hand([JOIN_THE_MAESTROS])
            .mana_pool(mana![4, B]),
        P2,
    ]);
    let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
    let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(join).accept()])?;
    game.act(p1, actions::Action::Choose(vec![ornithopter.into()]))?;
    assert!(
        game.last_rejection().is_some(),
        "702.153a: a creature with power 0 cannot pay casualty 2"
    );
    game.play([p1.sacrifice([bears])])?;
    assert!(
        game.moved(bears).to(GRAVEYARD).of(p1),
        "702.153a: a 2/2 pays casualty 2 after the rejected creature"
    );
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_one, _two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
    assert!(game.card(ornithopter).is_in(BATTLEFIELD).of(p1));
    Ok(())
}

#[test]
fn casualty_reads_the_creature_s_current_power() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER])
            .hand([GIANT_GROWTH, JOIN_THE_MAESTROS])
            .mana_pool(mana![G, 4, B]),
        P2,
    ]);
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
    let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    game.play([
        p1.cast(growth).targeting(ornithopter).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.cast(join).accept()])?;
    game.play([p1.sacrifice([ornithopter])])?;
    assert!(
        game.last_rejection().is_none(),
        "702.153a: a 0/2 pumped to 3/5 pays casualty 2: {:?}",
        game.last_rejection()
    );
    assert!(game.moved(ornithopter).to(GRAVEYARD).of(p1));
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_one, _two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
    Ok(())
}

#[test]
fn casualty_copies_a_spell_countered_in_response() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(join).accept()])?;
    game.play([p1.sacrifice([bears])])?;
    game.play([p1.pass_priority()])?;
    let [join_on_stack] = game.stack().exactly::<1>(JOIN_THE_MAESTROS)?;
    game.play([p2.cast(cancel).targeting(join_on_stack)])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    let [_one] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OGRE_WARRIOR_TOKEN)?;
    assert!(game.moved(join).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn casualty_copy_may_choose_a_new_target() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([LIGHT_EM_UP]).mana_pool(mana![1, R]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
    ]);
    let [light] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHT_EM_UP)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [target_one, target_two] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([p1.cast(light).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(target_one)])?;
    game.play([p1.sacrifice([bears])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(target_two)])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(
        game.moved(target_one).to(GRAVEYARD).of(p2),
        "702.153a: the original spell dealt 2 damage to its target"
    );
    assert!(
        game.moved(target_two).to(GRAVEYARD).of(p2),
        "707.10c: the copy dealt 2 damage to its new target"
    );
    Ok(())
}

#[test]
fn casualty_copy_fizzles_when_its_only_target_becomes_illegal_but_the_original_resolves()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([LIGHT_EM_UP]).mana_pool(mana![1, R]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [light] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHT_EM_UP)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [target_one, target_two] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.cast(light).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(target_one)])?;
    game.play([p1.sacrifice([bears])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(target_two)])?;
    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(target_two).pass_priority(),
        p1.pass_priority(),
    ])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    let [bear_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p2.arrange_graveyard([bolt_buried, bear_buried])])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    game.tick();
    assert!(
        game.moved(target_two).to(GRAVEYARD).of(p2),
        "608.2b: Lightning Bolt removes the copy's only target"
    );
    assert!(
        game.moved(target_one).to(GRAVEYARD).of(p2),
        "608.2b: the original, with a legal target, resolves and deals 2 damage"
    );
    assert!(game.moved(light).to(GRAVEYARD).of(p1));
    game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHT_EM_UP)?;
    game.player(p1).cards_in(HAND).exactly::<0>(LIGHT_EM_UP)?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(LIGHT_EM_UP)?;
    assert!(
        game.stack().exactly::<0>(LIGHT_EM_UP).is_ok(),
        "704.5e: the fizzled copy is in no zone afterwards"
    );
    Ok(())
}
