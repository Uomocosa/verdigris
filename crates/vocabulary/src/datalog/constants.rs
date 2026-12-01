pub const CANDIDATE: frogmyr::Rel = frogmyr::Rel("candidate");
pub const VIOLATES: frogmyr::Rel = frogmyr::Rel("violates");
pub const WAIVED: frogmyr::Rel = frogmyr::Rel("waived");
pub const HAS: frogmyr::Rel = frogmyr::Rel("has");
pub const HAS_KEYWORD: frogmyr::Rel = frogmyr::Rel("has_keyword");
pub const CARD_VAR: &str = "C";
pub const PLAYER_VAR: &str = "P";
pub const HOLDS_PREFIX: &str = "holds_";

pub const CREATURE: &str = "creature";
pub const ON_BATTLEFIELD: &str = "on_battlefield";
pub const TAPPED: &str = "tapped";
pub const SUMMONING_SICK: &str = "summoning_sick";
pub const TOKEN: &str = "token";
pub const ATTACKING: &str = "attacking";

#[cfg(test)]
mod tests {
    use super::ATTACKING;
    use super::CANDIDATE;
    use super::CARD_VAR;
    use super::CREATURE;
    use super::HAS;
    use super::HAS_KEYWORD;
    use super::HOLDS_PREFIX;
    use super::ON_BATTLEFIELD;
    use super::PLAYER_VAR;
    use super::SUMMONING_SICK;
    use super::TAPPED;
    use super::TOKEN;
    use super::VIOLATES;
    use super::WAIVED;

    #[test]
    fn test_usage() {
        assert_eq!(CANDIDATE, frogmyr::Rel("candidate"));
        assert_eq!(VIOLATES, frogmyr::Rel("violates"));
        assert_eq!(WAIVED, frogmyr::Rel("waived"));
        assert_eq!(HAS, frogmyr::Rel("has"));
        assert_eq!(HAS_KEYWORD, frogmyr::Rel("has_keyword"));
        assert_eq!(CARD_VAR, "C");
        assert_eq!(PLAYER_VAR, "P");
        assert_eq!(HOLDS_PREFIX, "holds_");
        assert_eq!(CREATURE, "creature");
        assert_eq!(ON_BATTLEFIELD, "on_battlefield");
        assert_eq!(TAPPED, "tapped");
        assert_eq!(SUMMONING_SICK, "summoning_sick");
        assert_eq!(TOKEN, "token");
        assert_eq!(ATTACKING, "attacking");
    }
}
