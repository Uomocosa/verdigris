use std::process::ExitCode;

#[cfg(not(target_family = "wasm"))]
pub fn run_program() -> ExitCode {
    use std::path::PathBuf;

    use crate::{Lobby, Server};

    let page_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("page")))
        .unwrap_or_else(|| PathBuf::from("page"));
    let cache_home = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    let cards_dir = cache_home.map_or_else(
        || PathBuf::from("cards"),
        |base| base.join("verdigris").join("cards"),
    );
    let secret = match Lobby::new_secret() {
        Ok(secret) => secret,
        Err(error) => {
            eprintln!("verdigris-server: could not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    let server = Server::from_parts(secret, page_dir, cards_dir);
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("verdigris-server: could not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(server.serve_program())
}

#[cfg(target_family = "wasm")]
pub fn run_program() -> ExitCode {
    ExitCode::FAILURE
}

// no test_usage necessary
