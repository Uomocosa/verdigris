use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn tribute_paid_by_the_chosen_opponent_enters_with_three_counters() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SNAKE_OF_THE_GOLDEN_GROVE]).mana_pool(mana![4, G]),
        P2,
    ]);
    let [snake] = game.player(p1).cards_in(HAND).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
    game.play([p1.cast(snake).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose an opponent for tribute");
    };
    assert_eq!(choice.player, p1.id);
    game.play([p1.choose_defending_player(p2), p2.accept()])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.tick();

    let [entered] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 3);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert_eq!(game.life(p1), 20);
    Ok(())
}

#[test]
fn tribute_unpaid_enters_without_counters_and_you_gain_4_life() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SNAKE_OF_THE_GOLDEN_GROVE]).mana_pool(mana![4, G]),
        P2,
    ]);
    let [snake] = game.player(p1).cards_in(HAND).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
    game.play([p1.cast(snake).pass_priority(), p2.pass_priority()])?;

    game.play([p1.choose_defending_player(p2), p2.decline()])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    game.tick();

    let [entered] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SNAKE_OF_THE_GOLDEN_GROVE)?;
    assert_eq!(game.get::<counters::Counters>(entered), None);
    assert_eq!(game.life(p1), 24);
    Ok(())
}
