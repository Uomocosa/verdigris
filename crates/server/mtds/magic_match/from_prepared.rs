use bevy::prelude::Entity;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::turns;

use crate::{EngineHost, MagicMatch};

pub fn from_prepared(
    turn_number: u32,
    step: turns::Step,
    setups: [testing::PlayerSetup; 2],
) -> MagicMatch {
    let (game, players) = testing::MockGame::builder().turn(turn_number, step).players(setups);
    let starting_seat = u32::try_from(
        players.iter().position(|player| Entity::from(*player) == *game.turn().active).unwrap_or(0),
    )
    .unwrap_or(0);
    let mut hosted = MagicMatch::from_engine_host(EngineHost { game, players }, starting_seat);
    hosted.settle();
    hosted
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, P1, P2};
    use verdigris_rule_engine::turns;

    use super::from_prepared;

    #[test]
    fn test_usage() {
        let mut game = from_prepared(
            1,
            turns::Step::PrecombatMain,
            [P1.battlefield([GRIZZLY_BEARS]), P2],
        );
        assert_eq!(game.auto_pass, [false, false]);
        let view = game.view(0);
        assert_eq!(view.turn_number, 1);
        assert_eq!(view.players[0].battlefield.len(), 1);
        assert_eq!(view.players[0].battlefield[0].name(), "Grizzly Bears");
    }
}
