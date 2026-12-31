use crate::BATTLEFIELD;
use bevy::prelude::Entity;

use crate::pt;

const DEVOTED_RETAINER: testing::Card =
    testing::Card::from_reference(magic_vocabulary::testing::DEVOTED_RETAINER);
const FROST_GIANT: testing::Card =
    testing::Card::from_reference(magic_vocabulary::testing::FROST_GIANT);
use crate::testing;
use crate::turns;
pub fn an_attacker_triggers_once_it_becomes_blocked<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.battlefield([testing::CHUB_TOAD]),
        testing::P2.battlefield([DEVOTED_RETAINER]),
    ]);
    let [toad] =
        game.as_mock_game().player(p1).cards_in(BATTLEFIELD).exactly::<1>(testing::CHUB_TOAD)?;
    let [retainer] =
        game.as_mock_game().player(p2).cards_in(BATTLEFIELD).exactly::<1>(DEVOTED_RETAINER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([toad]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(retainer, toad)]),
    ])?;

    assert_eq!(game.as_mock_game().trigger_sources().len(), 2);
    assert!(game.as_mock_game().trigger_sources().contains(&toad.into()));
    assert!(game.as_mock_game().trigger_sources().contains(&retainer.into()));
    assert_eq!(game.as_mock_game().pt(toad), Some(pt!(1, 1)));
    assert_eq!(game.as_mock_game().pt(retainer), Some(pt!(1, 1)));

    let mut on_stack = game.as_mock_game().trigger_sources().len();
    let mut rounds: u32 = 0;
    while on_stack > 0 {
        game.as_mock_game_mut().pass_priority_all()?;
        let remaining = game.as_mock_game().trigger_sources().len();
        assert!(remaining <= on_stack, "trigger count grew while resolving");
        on_stack = remaining;
        rounds = rounds.saturating_add(1);
        assert!(rounds <= 4, "triggers did not leave the stack");
    }
    game.as_mock_game_mut().pass_priority()?;

    assert_eq!(game.as_mock_game().pt(toad), Some(pt!(4, 4)));
    assert_eq!(game.as_mock_game().pt(retainer), Some(pt!(2, 2)));

    let (mut game, [p1, p2]) = G::new([
        testing::P1.battlefield([FROST_GIANT]),
        testing::P2.battlefield([testing::GRIZZLY_BEARS, testing::GRIZZLY_BEARS]),
    ]);
    let [giant] = game.as_mock_game().player(p1).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
    let [bear_1, bear_2] = game
        .as_mock_game()
        .player(p2)
        .cards_in(BATTLEFIELD)
        .exactly::<2>(testing::GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([giant]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(bear_1, giant), (bear_2, giant)]),
    ])?;

    assert_eq!(game.as_mock_game().trigger_sources().len(), 1);
    assert!(game.as_mock_game().trigger_sources().contains(&Entity::from(giant)));
    assert_eq!(game.as_mock_game().pt(giant), Some(pt!(4, 4)));

    game.as_mock_game_mut().pass_priority_all()?;
    game.as_mock_game_mut().pass_priority()?;

    assert_eq!(game.as_mock_game().pt(giant), Some(pt!(6, 6)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::an_attacker_triggers_once_it_becomes_blocked;

    #[test]
    fn test_usage() -> TestResult {
        let result = an_attacker_triggers_once_it_becomes_blocked::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
