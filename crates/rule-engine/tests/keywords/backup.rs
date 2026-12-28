use crate::PLUS_ONE_PLUS_ONE;
use crate::counters;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use vocabulary::terms;

#[test]
fn backup_grants_scorn_blade_berserkers_activated_ability_to_another_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SCORN_BLADE_BERSERKER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![B, 1]),
        P2,
    ]);
    let [berserker_card] = game.player(p1).cards_in(HAND).exactly::<1>(SCORN_BLADE_BERSERKER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(berserker_card).pass_priority(), p2.pass_priority()])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..5 {
        game.tick();
    }
    assert_eq!(
        game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.165a setup: the target got its counter"
    );
    game.play([p1.activate_ability(bears.activated_ability_at(terms::AbilityIndex(0)))])?;
    assert!(
        game.last_rejection().is_none(),
        "602.2a/613.1f: the granted activated ability can be activated, got {:?}",
        game.last_rejection()
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.moved(bears).to(GRAVEYARD).of(p1),
        "702.165a: the granted ability sacrifices its own creature"
    );
    assert!(
        game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
        "702.165a: the granted ability draws a card"
    );
    let activations = game.did_rows::<events::Activate>();
    assert!(
        activations.iter().any(|row| row.arg == *events::Activate::PERMANENT
            && row.value == frogmyr::Value::Entity(bears.to_bits())),
        "602.2a: the activation names the creature with the granted ability"
    );
    assert!(
        activations
            .iter()
            .any(|row| row.arg == *events::Activate::ABILITY
                && row.value == frogmyr::Value::Int(0)),
        "602.5c: the granted ability is its own entry in the creature's list"
    );
    Ok(())
}
