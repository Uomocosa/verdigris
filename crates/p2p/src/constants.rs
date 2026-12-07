use freenet_libp2p_bevy_core::game_session::SessionVersion;

/// The version every peer of a verdigris game must share: a game refuses to start or
/// resume when another player's version differs (see `game_session::SessionGate`).
#[must_use]
pub fn session_version() -> SessionVersion {
    SessionVersion(concat!("verdigris ", env!("CARGO_PKG_VERSION")).to_owned())
}
