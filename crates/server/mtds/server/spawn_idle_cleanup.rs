use crate::Server;

#[cfg(not(target_family = "wasm"))]
pub fn spawn_idle_cleanup(server: &Server) {
    use std::time::Duration;

    use crate::Lobby;

    let lobby = server.lobby.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(30));
        loop {
            tick.tick().await;
            lobby.remove_idle_games(Lobby::now_millis());
        }
    });
}

#[cfg(target_family = "wasm")]
pub fn spawn_idle_cleanup(_server: &Server) {}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::spawn_idle_cleanup;
    use crate::Server;

    #[tokio::test]
    async fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        spawn_idle_cleanup(&server);
        assert_eq!(server.lobby.waiting_games().len(), 0);
    }
}
