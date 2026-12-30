/// The words a text change replaces or removes (702.96a, 702.148a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TextChangeKind {
    /// 702.96a: “replacing all instances of the word ‘target’ with the word ‘each’”.
    ReplaceAllTargetWithEach,
    /// 702.148a: “removing all text found within square brackets in the spell’s rules text”.
    RemoveAllInSquareBrackets,
}

#[cfg(test)]
mod tests {
    use super::TextChangeKind;

    #[test]
    fn test_usage() {
        assert_eq!(
            TextChangeKind::ReplaceAllTargetWithEach,
            TextChangeKind::ReplaceAllTargetWithEach
        );
        assert_ne!(
            TextChangeKind::ReplaceAllTargetWithEach,
            TextChangeKind::RemoveAllInSquareBrackets
        );
    }
}
