use crate::{FunnelStart, Server};

#[cfg(not(target_family = "wasm"))]
pub fn start_funnel_if_available(_server: &Server) -> Option<FunnelStart> {
    use crate::Tailscale;

    let Some(json) = Tailscale::status_json() else {
        eprintln!("verdigris-server: `tailscale` not found; serving on the home network only.");
        return None;
    };
    let Some(name) = Tailscale::dns_name_from_status_json(&json) else {
        eprintln!("verdigris-server: no Tailscale name found; serving on the home network only.");
        return None;
    };
    let Some(child) = Tailscale::start_funnel() else {
        eprintln!(
            "verdigris-server: could not start `tailscale funnel`; serving on the home network only."
        );
        return None;
    };
    Some(FunnelStart { name, child })
}

#[cfg(target_family = "wasm")]
pub fn start_funnel_if_available(_server: &Server) -> Option<FunnelStart> {
    None
}

// no test_usage necessary
