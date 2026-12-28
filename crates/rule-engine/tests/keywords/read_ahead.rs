use crate::actions;
use crate::mana;
use crate::testing::*;

#[test]
fn read_ahead_choosing_the_second_chapter_skips_the_first() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::LORE;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LOVE_SONG_OF_NIGHT_AND_DAY]).mana_pool(mana![2, W]),
        P2,
    ]);
    let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
    game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Modes(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose a starting chapter as the Saga enters");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.legal, [0, 1, 2].into_iter().collect());
    game.play([TestPlayerActions::of(p1).choose_modes(&[1])])?;

    let [entered] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
    assert_eq!(
        game.get::<counters::Counters>(entered).map_or(0, |held| held.get(LORE)),
        2,
        "702.155b: it enters with the chosen number of lore counters"
    );
    assert_eq!(game.stack().count(), 1, "714.2b: chapter II triggered");

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [bird] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BIRD_TOKEN)?;
    assert_eq!(
        game.pt(bird),
        Some(crate::pt!(1, 1)),
        "II: a 1/1 Bird token"
    );
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        0,
        "702.155a: chapter I does not trigger the turn it entered"
    );
    assert_eq!(game.player(p2).cards_in(HAND).count(), 0);
    assert!(game.player(p1).cards_in(BATTLEFIELD).has(LOVE_SONG_OF_NIGHT_AND_DAY));
    Ok(())
}
