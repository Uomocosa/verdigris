pub fn report_funnel_failure(output: &str, reason: &str) {
    eprintln!(
        "verdigris-server: `tailscale funnel` did not start: {reason}; serving on the home network only."
    );
    if output.contains("Access denied") || output.contains("operator") {
        eprintln!("To allow it, run once: sudo tailscale set --operator=$USER, then start again.");
    }
}

// no test_usage necessary
