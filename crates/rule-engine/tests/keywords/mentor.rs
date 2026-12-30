use crate::counters;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, PLUS_ONE_PLUS_ONE};

#[test]
fn mentor_puts_a_counter_on_a_lesser_power_attacking_target() -> TestResult {
    const SUNHOME_STALWART: Card =
        Card::from_reference(magic_vocabulary::testing::SUNHOME_STALWART);
    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([SUNHOME_STALWART, LLANOWAR_ELVES]), P2]);
    let [stalwart] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SUNHOME_STALWART)?;
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([stalwart, elves]),
    ])?;
    assert_eq!(game.target_choice(), Some(pick(1).from([*elves])));
    game.play([TestPlayerActions::of(p1).targeting(elves)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert_eq!(
        game.get::<counters::Counters>(elves).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SUNHOME_STALWART, GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [stalwart] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SUNHOME_STALWART)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([stalwart, bears, wolf]),
    ])?;
    assert!(game.play([TestPlayerActions::of(p1).targeting(bears)]).is_err());
    assert!(game.play([TestPlayerActions::of(p1).targeting(wolf)]).is_err());
    Ok(())
}
