use std::process::ExitCode;

use crate::Server;

#[cfg(not(target_family = "wasm"))]
pub async fn serve_program(server: &Server) -> ExitCode {
    use crate::web::constants::{FUNNEL_HTTPS_PORT, SERVER_PORT};

    let index = server.page_dir.join("index.html");
    if !index.is_file() {
        eprintln!(
            "verdigris-server: the page is missing in {}. Run `just server` to build it.",
            server.page_dir.display()
        );
        return ExitCode::FAILURE;
    }
    let listener = match std::net::TcpListener::bind(("0.0.0.0", SERVER_PORT)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!(
                "verdigris-server: port {SERVER_PORT} is taken ({error}). Stop the other program and run `just server` again."
            );
            return ExitCode::FAILURE;
        }
    };
    let mut funnel_start = server.start_funnel_if_available();
    if let Some(start) = &funnel_start {
        println!(
            "Send this link:   https://{}:{FUNNEL_HTTPS_PORT}/{}/",
            start.name, server.secret
        );
    }
    println!(
        "Home network:     http://{}:{SERVER_PORT}/{}/",
        Server::lan_address(),
        server.secret
    );
    println!("Stop with Ctrl+C. The link stops working then.");
    server.spawn_signal_watchers();
    let serve = server.serve_on(listener);
    tokio::pin!(serve);
    let result = loop {
        tokio::select! {
            outcome = &mut serve => break outcome,
            () = tokio::time::sleep(std::time::Duration::from_millis(200)) => {
                if let Some(start) = funnel_start.as_mut() {
                    match start.child.try_wait() {
                        Ok(Some(status)) => {
                            eprintln!("verdigris-server: `tailscale funnel` ended ({status}); serving on the home network only.");
                            funnel_start = None;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            eprintln!("verdigris-server: `tailscale funnel` could not be checked ({error}); serving on the home network only.");
                            funnel_start = None;
                        }
                    }
                }
            }
        }
    };
    server.lobby.stop_all_games("The server is stopping. Start a new game later.");
    if let Some(mut start) = funnel_start {
        let _killed = start.child.kill();
        let _waited = start.child.wait();
    }
    result
}

#[cfg(target_family = "wasm")]
pub async fn serve_program(_server: &Server) -> ExitCode {
    ExitCode::FAILURE
}

// no test_usage necessary
