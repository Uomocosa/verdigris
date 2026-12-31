use crate::Server;

#[cfg(not(target_family = "wasm"))]
pub fn spawn_signal_watchers(server: &Server) {
    #[cfg(unix)]
    {
        use std::sync::atomic::Ordering;

        let stopping = server.stopping.clone();
        tokio::spawn(async move {
            let mut stream =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate());
            if let Ok(stream) = &mut stream {
                stream.recv().await;
                stopping.store(true, Ordering::SeqCst);
            }
        });
    }
    let ctrl_c_server = server.clone();
    tokio::spawn(async move {
        let _ignored = tokio::signal::ctrl_c().await;
        ctrl_c_server.request_shutdown();
    });
}

#[cfg(target_family = "wasm")]
pub fn spawn_signal_watchers(_server: &Server) {}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;

    use super::spawn_signal_watchers;
    use crate::Server;

    #[tokio::test]
    async fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        spawn_signal_watchers(&server);
        assert!(!server.stopping.load(Ordering::SeqCst));
    }
}
