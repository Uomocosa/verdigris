pub const CANDIDATE: frogmyr::Rel = frogmyr::Rel("candidate");
pub const VIOLATES: frogmyr::Rel = frogmyr::Rel("violates");
pub const WAIVED: frogmyr::Rel = frogmyr::Rel("waived");
pub const CARD_VAR: &str = "C";
pub const PLAYER_VAR: &str = "P";
pub const HOLDS_PREFIX: &str = "holds_";

#[cfg(test)]
mod tests {
    use super::CANDIDATE;
    use super::CARD_VAR;
    use super::HOLDS_PREFIX;
    use super::PLAYER_VAR;
    use super::VIOLATES;
    use super::WAIVED;

    #[test]
    fn test_usage() {
        assert_eq!(CANDIDATE, frogmyr::Rel("candidate"));
        assert_eq!(VIOLATES, frogmyr::Rel("violates"));
        assert_eq!(WAIVED, frogmyr::Rel("waived"));
        assert_eq!(CARD_VAR, "C");
        assert_eq!(PLAYER_VAR, "P");
        assert_eq!(HOLDS_PREFIX, "holds_");
    }
}
