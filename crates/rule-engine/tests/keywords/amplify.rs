use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn amplify_revealing_a_beast_enters_with_a_counter_per_card_revealed() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GLOWERING_ROGON, BLASTODERM, BLASTODERM, GRIZZLY_BEARS]).mana_pool(mana![5, G]),
        P2,
    ]);
    let [rogon] = game.player(p1).cards_in(HAND).exactly::<1>(GLOWERING_ROGON)?;
    let [first_blastoderm, second_blastoderm] =
        game.player(p1).cards_in(HAND).exactly::<2>(BLASTODERM)?;
    game.play([p1.cast(rogon).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose a Beast card to reveal");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.id, actions::ChoiceId("614.12a/reveal"));
    game.play([p1.reveal([first_blastoderm, second_blastoderm])])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLOWERING_ROGON)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 2);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert!(game.card(first_blastoderm).is_in(HAND).of(p1));
    assert!(game.card(second_blastoderm).is_in(HAND).of(p1));
    Ok(())
}

#[test]
fn reveal_choice_uses_the_filter_it_is_written_with() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TEST_AMPLIFY_RED, LIGHTNING_BOLT, BLASTODERM]).mana_pool(mana![1, G]),
        P2,
    ]);
    let [amplify_red] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_AMPLIFY_RED)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [blastoderm] = game.player(p1).cards_in(HAND).exactly::<1>(BLASTODERM)?;
    game.play([p1.cast(amplify_red).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose a red card to reveal");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.id, actions::ChoiceId("614.12a/reveal"));
    game.play([p1.reveal([bolt])])?;
    assert_eq!(game.last_rejection().cloned(), None);

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_AMPLIFY_RED)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert!(game.card(bolt).is_in(HAND).of(p1));
    assert!(game.card(blastoderm).is_in(HAND).of(p1));
    Ok(())
}
