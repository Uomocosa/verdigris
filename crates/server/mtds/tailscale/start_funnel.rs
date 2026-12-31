use std::process::Child;
use std::sync::{Arc, Mutex};

#[cfg(not(target_family = "wasm"))]
use crate::web;

#[cfg(not(target_family = "wasm"))]
pub fn start_funnel() -> Option<(Child, Arc<Mutex<String>>)> {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;

    let output = Arc::new(Mutex::new(String::new()));
    let mut child = std::process::Command::new("tailscale")
        .args([
            "funnel",
            &format!("--https={}", web::constants::FUNNEL_HTTPS_PORT),
            &format!("http://127.0.0.1:{}", web::constants::SERVER_PORT),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(stdout) = child.stdout.take() {
        let shared = output.clone();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let mut text =
                            shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        text.push_str(&line);
                    }
                }
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let shared = output.clone();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let mut text =
                            shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        text.push_str(&line);
                    }
                }
            }
        });
    }
    Some((child, output))
}

#[cfg(target_family = "wasm")]
pub fn start_funnel() -> Option<(Child, Arc<Mutex<String>>)> {
    None
}

// no test_usage necessary
