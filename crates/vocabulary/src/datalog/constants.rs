use crate::datalog::Symbols;

pub const CANDIDATE: frogmyr::Rel = frogmyr::Rel("candidate");
pub const VIOLATES: frogmyr::Rel = frogmyr::Rel("violates");
pub const WAIVED: frogmyr::Rel = frogmyr::Rel("waived");
pub const HAS: frogmyr::Rel = frogmyr::Rel("has");
pub const HAS_KEYWORD: frogmyr::Rel = frogmyr::Rel("has_keyword");
pub const CARD_VAR: &str = "C";
pub const PLAYER_VAR: &str = "P";
pub const HOLDS_PREFIX: &str = "holds_";

pub const CARD_TYPE: frogmyr::Rel = frogmyr::Rel("card_type");
pub const IN_ZONE: frogmyr::Rel = frogmyr::Rel("in_zone");
pub const OWNER: frogmyr::Rel = frogmyr::Rel("owner");
pub const BLOCKING: frogmyr::Rel = frogmyr::Rel("blocking");
pub const PRIORITY: frogmyr::Rel = frogmyr::Rel("priority");
pub const ACTIVE: frogmyr::Rel = frogmyr::Rel("active");
pub const STEP: frogmyr::Rel = frogmyr::Rel("step");
pub const MAIN_STEP: frogmyr::Rel = frogmyr::Rel("main_step");
pub const STACK_EMPTY: frogmyr::Rel = frogmyr::Rel("stack_empty");
pub const LAND_PLAY_AVAILABLE: frogmyr::Rel = frogmyr::Rel("land_play_available");
pub const CONTROLLER: frogmyr::Rel = frogmyr::Rel("controller");
pub const YOU_CONTROL: frogmyr::Rel = frogmyr::Rel("you_control");

pub const CREATURE: &str = "creature";
pub const ON_BATTLEFIELD: &str = "on_battlefield";
pub const TAPPED: &str = "tapped";
pub const SUMMONING_SICK: &str = "summoning_sick";
pub const TOKEN: &str = "token";
pub const ATTACKING: &str = "attacking";

pub const LAND: &str = Symbols::card_type(crate::cards::CardType::Land);
pub const INSTANT: &str = Symbols::card_type(crate::cards::CardType::Instant);
pub const HAND: &str = Symbols::zone(crate::zones::Zone::Hand);
pub const PRECOMBAT_MAIN: &str = Symbols::step(crate::turns::Step::PrecombatMain);
pub const POSTCOMBAT_MAIN: &str = Symbols::step(crate::turns::Step::PostcombatMain);

#[cfg(test)]
mod tests {
    use super::ACTIVE;
    use super::ATTACKING;
    use super::BLOCKING;
    use super::CANDIDATE;
    use super::CARD_TYPE;
    use super::CARD_VAR;
    use super::CONTROLLER;
    use super::CREATURE;
    use super::HAND;
    use super::HAS;
    use super::HAS_KEYWORD;
    use super::HOLDS_PREFIX;
    use super::IN_ZONE;
    use super::INSTANT;
    use super::LAND;
    use super::LAND_PLAY_AVAILABLE;
    use super::MAIN_STEP;
    use super::ON_BATTLEFIELD;
    use super::OWNER;
    use super::PLAYER_VAR;
    use super::POSTCOMBAT_MAIN;
    use super::PRECOMBAT_MAIN;
    use super::PRIORITY;
    use super::STACK_EMPTY;
    use super::STEP;
    use super::SUMMONING_SICK;
    use super::TAPPED;
    use super::TOKEN;
    use super::VIOLATES;
    use super::WAIVED;
    use super::YOU_CONTROL;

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
        assert_eq!(CARD_TYPE, frogmyr::Rel("card_type"));
        assert_eq!(IN_ZONE, frogmyr::Rel("in_zone"));
        assert_eq!(OWNER, frogmyr::Rel("owner"));
        assert_eq!(BLOCKING, frogmyr::Rel("blocking"));
        assert_eq!(PRIORITY, frogmyr::Rel("priority"));
        assert_eq!(ACTIVE, frogmyr::Rel("active"));
        assert_eq!(STEP, frogmyr::Rel("step"));
        assert_eq!(MAIN_STEP, frogmyr::Rel("main_step"));
        assert_eq!(STACK_EMPTY, frogmyr::Rel("stack_empty"));
        assert_eq!(LAND_PLAY_AVAILABLE, frogmyr::Rel("land_play_available"));
        assert_eq!(CONTROLLER, frogmyr::Rel("controller"));
        assert_eq!(YOU_CONTROL, frogmyr::Rel("you_control"));
        assert_eq!(LAND, "Land");
        assert_eq!(INSTANT, "Instant");
        assert_eq!(HAND, "Hand");
        assert_eq!(PRECOMBAT_MAIN, "PrecombatMain");
        assert_eq!(POSTCOMBAT_MAIN, "PostcombatMain");
    }
}
