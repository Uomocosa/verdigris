#[cfg(test)]
use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn fading_removes_a_fade_counter_each_upkeep_and_sacrifices_when_it_cant() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([BLASTODERM]).mana_pool(mana![2, G, G]), P2]);
    let [blastoderm] = game.player(p1).cards_in(HAND).exactly::<1>(BLASTODERM)?;
    game.play([p1.cast(blastoderm).pass_priority(), p2.pass_priority()])?;
    let [blastoderm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLASTODERM)?;
    let fade_counters = |game: &MockGame| {
        game.get::<counters::Counters>(blastoderm)
            .map_or(0, |held| held.get(magic_vocabulary::FADE))
    };
    assert_eq!(fade_counters(&game), 3);

    for remaining in [2, 1, 0] {
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(fade_counters(&game), remaining);
    }

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(blastoderm).to(GRAVEYARD).of(p1));
    Ok(())
}
