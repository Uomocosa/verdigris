use crate::{Command, Server};

pub fn set_seat_auto_pass(
    server: &Server,
    code: &str,
    seat: u32,
    is_enabled: bool,
) -> Result<(), String> {
    server.lobby.send_to_thread(
        code,
        Command::SetAutoPass {
            seat,
            is_auto_pass_enabled: is_enabled,
        },
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::Server;

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "secretsecretsecretsecret".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        assert_eq!(
            server.set_seat_auto_pass("ZZZZ", 0, false),
            Err("There is no game ZZZZ. Check the code and try again.".to_owned())
        );
    }
}
