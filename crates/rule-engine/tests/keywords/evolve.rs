use crate::PLUS_ONE_PLUS_ONE;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn evolve_puts_a_counter_when_a_larger_creature_enters() -> TestResult {
    const CLOUDFIN_RAPTOR: Card = Card::from_reference(magic_vocabulary::testing::CLOUDFIN_RAPTOR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([CLOUDFIN_RAPTOR])
            .hand([GRIZZLY_BEARS, GRIZZLY_BEARS, GIANT_GROWTH])
            .mana_pool(mana![2, G, G, G]),
        P2,
    ]);
    let [raptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLOUDFIN_RAPTOR)?;
    let [bears, later_bears] = game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
    game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.stack().count(), 1);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<counters::Counters>(raptor).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    game.play([p1.cast(later_bears).pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.stack().count(), 1);
    game.play([
        p1.cast(growth).targeting(raptor).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.pass_priority()?;
    assert_eq!(game.pt(raptor), Some(crate::pt!(+4, +5)));
    game.play([p2.pass_priority()])?;
    assert_eq!(game.stack().count(), 0);
    assert_eq!(
        game.get::<counters::Counters>(raptor).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    Ok(())
}

#[test]
fn evolve_ignores_an_entering_creature_that_is_not_larger() -> TestResult {
    const CLOUDFIN_RAPTOR: Card = Card::from_reference(magic_vocabulary::testing::CLOUDFIN_RAPTOR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([CLOUDFIN_RAPTOR]).hand([CLOUDFIN_RAPTOR]).mana_pool(mana![U]),
        P2,
    ]);
    let [raptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLOUDFIN_RAPTOR)?;
    let [entering] = game.player(p1).cards_in(HAND).exactly::<1>(CLOUDFIN_RAPTOR)?;
    game.play([p1.cast(entering).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.get::<counters::Counters>(raptor).is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );
    Ok(())
}
