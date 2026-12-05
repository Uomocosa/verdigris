use crate::cards;

pub fn is_blocked(manifest: &cards::CardImageManifest, name: &str, now: u64) -> bool {
    manifest.negative_names.get(name).is_some_and(|until| *until > now)
        || manifest.failed_names.get(name).is_some_and(|until| *until > now)
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::is_blocked;

    #[test]
    fn test_usage() {
        let mut manifest = cards::CardImageManifest::default();
        manifest.record_not_found("Unknown Card", 100);
        assert!(is_blocked(&manifest, "Unknown Card", 100));
        assert!(!is_blocked(&manifest, "Unknown Card", 86_501));
    }
}
