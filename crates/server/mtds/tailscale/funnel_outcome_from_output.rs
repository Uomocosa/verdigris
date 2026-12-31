use crate::FunnelOutcome;

pub fn funnel_outcome_from_output(output: &str) -> FunnelOutcome {
    if output.contains("https://") && output.contains(":8443") {
        return FunnelOutcome::Working;
    }
    for line in output.lines() {
        let trimmed = line.trim();
        let lowered = trimmed.to_lowercase();
        if lowered.contains("denied") || lowered.contains("error") {
            return FunnelOutcome::Failed(trimmed.to_owned());
        }
    }
    FunnelOutcome::Pending
}

#[cfg(test)]
mod tests {
    use crate::FunnelOutcome;

    use super::funnel_outcome_from_output;

    #[test]
    fn test_usage() {
        let denied = "sending serve config: Access denied: serve config denied\nUse 'sudo tailscale funnel ...'\nTo not require root, use 'sudo tailscale set --operator=$USER' once.\n";
        match funnel_outcome_from_output(denied) {
            FunnelOutcome::Failed(reason) => {
                assert!(reason.contains("Access denied"), "reason: {reason}");
            }
            other => panic!("expected Failed, got {other:?}"),
        }
        let working =
            "Available on the internet:\n\nhttps://uomocosa-desktop.tail4e4f92.ts.net:8443/\n";
        assert_eq!(funnel_outcome_from_output(working), FunnelOutcome::Working);
        assert_eq!(funnel_outcome_from_output(""), FunnelOutcome::Pending);
        assert_eq!(
            funnel_outcome_from_output("starting funnel"),
            FunnelOutcome::Pending
        );
    }
}
