use crate::{FunnelStart, Server};

#[cfg(not(target_family = "wasm"))]
pub fn start_funnel_if_available(_server: &Server) -> Option<FunnelStart> {
    use std::time::Duration;

    use crate::{FunnelOutcome, Tailscale};

    let Some(json) = Tailscale::status_json() else {
        eprintln!("verdigris-server: `tailscale` not found; serving on the home network only.");
        return None;
    };
    let Some(name) = Tailscale::dns_name_from_status_json(&json) else {
        eprintln!("verdigris-server: no Tailscale name found; serving on the home network only.");
        return None;
    };
    let Some((mut child, output)) = Tailscale::start_funnel() else {
        eprintln!(
            "verdigris-server: could not start `tailscale funnel`; serving on the home network only."
        );
        return None;
    };
    let mut attempts = 0_u32;
    loop {
        let snapshot = output.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        match Tailscale::funnel_outcome_from_output(&snapshot) {
            FunnelOutcome::Working => {
                return Some(FunnelStart {
                    name,
                    child,
                    output,
                });
            }
            FunnelOutcome::Failed(reason) => {
                Tailscale::report_funnel_failure(&snapshot, &reason);
                let _killed = child.kill();
                let _waited = child.wait();
                return None;
            }
            FunnelOutcome::Pending => {}
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                std::thread::sleep(Duration::from_millis(200));
                let settled =
                    output.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
                return match Tailscale::funnel_outcome_from_output(&settled) {
                    FunnelOutcome::Working => Some(FunnelStart {
                        name,
                        child,
                        output,
                    }),
                    FunnelOutcome::Failed(reason) => {
                        Tailscale::report_funnel_failure(&settled, &reason);
                        None
                    }
                    FunnelOutcome::Pending => {
                        let reason = format!("`tailscale funnel` ended ({status})");
                        Tailscale::report_funnel_failure(&settled, &reason);
                        None
                    }
                };
            }
            Ok(None) => {}
            Err(error) => {
                let reason = format!("could not be checked ({error})");
                Tailscale::report_funnel_failure(&snapshot, &reason);
                let _killed = child.kill();
                let _waited = child.wait();
                return None;
            }
        }
        attempts = attempts.saturating_add(1);
        if attempts >= 100 {
            let timed_out =
                output.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            Tailscale::report_funnel_failure(
                &timed_out,
                "`tailscale funnel` gave no public address within 10 seconds",
            );
            let _killed = child.kill();
            let _waited = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(target_family = "wasm")]
pub fn start_funnel_if_available(_server: &Server) -> Option<FunnelStart> {
    None
}

// no test_usage necessary
