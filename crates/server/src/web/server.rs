use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};

use atomic_delegate_macros::atomic_delegates;

use crate::{
    ClientMessage, Command, ConnState, CreatedGame, EventSender, FunnelStart, GameEvent, Lobby,
    Outbox, PageResponse, ServerMessage, WebResponse, WebSocketConnection,
};

#[derive(Clone)]
pub struct Server {
    pub(crate) secret: String,
    pub(crate) page_dir: PathBuf,
    pub(crate) cards_dir: PathBuf,
    pub(crate) lobby: std::sync::Arc<Lobby>,
    pub(crate) connections: std::sync::Arc<AtomicUsize>,
    pub(crate) stopping: std::sync::Arc<AtomicBool>,
    pub(crate) events: std::sync::Arc<Mutex<Option<EventSender>>>,
    pub(crate) next_connection_id: std::sync::Arc<AtomicU64>,
}

#[atomic_delegates]
impl Server {
    pub fn from_parts(secret: String, page_dir: PathBuf, cards_dir: PathBuf) -> Self {}
}

#[rustfmt::skip]
impl Server {
    pub fn request_shutdown(&self) { self.stopping.store(true, std::sync::atomic::Ordering::SeqCst); }
}

#[atomic_delegates]
impl Server {
    pub async fn serve_on(&self, listener: TcpListener) -> ExitCode {}

    pub fn run_program() -> ExitCode {}

    pub async fn serve_program(&self) -> ExitCode {}

    pub fn page_file(
        &self,
        name: &str,
        does_accept_gzip: bool,
        if_none_match: Option<&str>,
    ) -> PageResponse {
    }

    pub fn card_file(&self, name: &str) -> PageResponse {}

    pub fn content_type_for(name: &str) -> String {}

    pub fn lan_address() -> String {}

    pub fn respond_to(page: PageResponse) -> WebResponse {}

    pub async fn handle_socket(&self, socket: WebSocketConnection) {}

    pub async fn wait_for_shutdown(&self) {}
}

#[atomic_delegates]
impl Server {
    pub(crate) fn events_sender(&self) -> Option<EventSender> {}

    pub(crate) fn joined_reply(
        &self,
        conn: &mut ConnState,
        created: CreatedGame,
    ) -> Vec<ServerMessage> {
    }

    pub(crate) fn forward_command(&self, conn: &ConnState, command: Command) -> Vec<ServerMessage> {
    }

    pub(crate) fn handle_game_event(&self, event: GameEvent) {}

    pub(crate) fn set_events_sender(&self, sender: Option<EventSender>) {}

    pub(crate) fn spawn_idle_cleanup(&self) {}

    pub(crate) fn start_funnel_if_available(&self) -> Option<FunnelStart> {}

    pub(crate) fn spawn_signal_watchers(&self) {}

    pub(crate) fn on_client_message(
        &self,
        conn: &mut ConnState,
        message: ClientMessage,
        outbox: &Outbox,
    ) -> Vec<ServerMessage> {
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::Server;

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "secretsecretsecretsecret".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        assert_eq!(
            Server::content_type_for("verdigris_ui_bg.wasm"),
            "application/wasm"
        );
        assert_eq!(server.page_file("index.html", false, None).status, 404);
    }
}
