#[cfg(test)]
use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn cumulative_upkeep_pays_when_accepted_and_keeps_the_permanent() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Untap).players([
        P1.battlefield([FLOW_OF_MAGGOTS, FOREST]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [flow] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOW_OF_MAGGOTS)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let age_counters = |game: &MockGame| {
        game.get::<counters::Counters>(flow).map_or(0, |held| held.get(magic_vocabulary::AGE))
    };

    game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        age_counters(&game),
        1,
        "702.24a: the counter is put before the choice"
    );
    game.play([p1.accept()])?;
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "118.12: the cost is held until the payer taps a mana source"
    );
    assert!(!game.is_tapped(forest));

    game.act(p1, actions::Action::PassPriority)?;
    game.act(p2, actions::Action::cast(bolt.into()))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
        "117.2e: no player has priority while the ability is resolving"
    );

    game.play([p1.activate_ability(forest.ability())])?;
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "the cost was paid"
    );
    assert!(game.is_tapped(forest));
    assert!(game.card(flow).is_in(BATTLEFIELD).of(p1));

    game.play([p1.pass_priority()])?;
    assert_eq!(
        game.priority_player(),
        Some(p2.id),
        "117.3b: the active player receives priority after the ability resolves"
    );
    Ok(())
}

#[test]
fn cumulative_upkeep_sacrifices_without_a_question_when_it_cant_pay() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder()
        .turn(1, turns::Step::Untap)
        .players([P1.battlefield([FLOW_OF_MAGGOTS]), P2]);
    let [flow] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOW_OF_MAGGOTS)?;

    game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority()])?;

    assert!(
        game.pending_choice().is_none(),
        "608.2d: nothing can pay, so no question"
    );
    assert!(game.moved(flow).to(GRAVEYARD).of(p1));
    Ok(())
}
