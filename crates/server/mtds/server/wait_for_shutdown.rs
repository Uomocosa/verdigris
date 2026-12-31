use crate::Server;

#[cfg(not(target_family = "wasm"))]
pub async fn wait_for_shutdown(server: &Server) {
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    while !server.stopping.load(Ordering::SeqCst) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[cfg(target_family = "wasm")]
pub async fn wait_for_shutdown(_server: &Server) {
    std::future::pending::<()>().await;
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::wait_for_shutdown;
    use crate::Server;

    #[tokio::test]
    async fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let waiting = server.clone();
        let handle = tokio::spawn(async move { wait_for_shutdown(&waiting).await });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(!handle.is_finished());
        server.request_shutdown();
        let outcome = tokio::time::timeout(Duration::from_secs(5), handle).await;
        assert!(outcome.is_ok());
    }
}
