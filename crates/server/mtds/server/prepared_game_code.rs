use verdigris_rule_engine::testing;
use verdigris_rule_engine::turns;

use crate::Server;

pub fn prepared_game_code(
    server: &Server,
    turn_number: u32,
    step: turns::Step,
    setups: [testing::PlayerSetup; 2],
) -> Result<String, String> {
    let events =
        server.events_sender().ok_or_else(|| "the server is not serving yet".to_owned())?;
    let created = server.lobby.create_prepared_game(turn_number, step, setups, events)?;
    Ok(created.code)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use verdigris_rule_engine::testing::{P1, P2};
    use verdigris_rule_engine::turns;

    use crate::Server;

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "secretsecretsecretsecret".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        assert_eq!(
            server.prepared_game_code(1, turns::Step::PrecombatMain, [P1, P2]),
            Err("the server is not serving yet".to_owned())
        );
    }
}
