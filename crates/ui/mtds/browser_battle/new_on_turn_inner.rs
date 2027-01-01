#[cfg(test)]
use verdigris_rule_engine::turns;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn new_on_turn_inner(
    turn_number: u32,
    step: turns::Step,
    players: [verdigris_rule_engine::testing::PlayerSetup; 2],
) -> (
    testing::browser_battle::BrowserBattle,
    [verdigris_rule_engine::testing::TestPlayer; 2],
) {
    let (mut game, test_players) = verdigris_rule_engine::testing::MockGame::builder()
        .turn(turn_number, step)
        .players(players.clone());
    game.tick();
    let battle = testing::browser_battle::BrowserBattle::from_battle_setup(
        turn_number,
        step,
        Some(players),
        game,
        test_players,
    );
    (battle, test_players)
}

// no test_usage necessary
