use std::process::Child;

#[cfg(not(target_family = "wasm"))]
use crate::web;

#[cfg(not(target_family = "wasm"))]
pub fn start_funnel() -> Option<Child> {
    std::process::Command::new("tailscale")
        .args([
            "funnel",
            &format!("--https={}", web::constants::FUNNEL_HTTPS_PORT),
            &format!("http://127.0.0.1:{}", web::constants::SERVER_PORT),
        ])
        .spawn()
        .ok()
}

#[cfg(target_family = "wasm")]
pub fn start_funnel() -> Option<Child> {
    None
}

// no test_usage necessary
