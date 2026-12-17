#[cfg(test)]
mod tests {
    use crate::events;
    use std::collections::HashSet;

    #[test]
    fn assign_combat_damage_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [crate::events::assign_combat_damage::NOT_A_BLOCKER] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
    #[test]
    fn activate_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [
            crate::events::activate::SUMMONING_SICK,
            crate::events::activate::NO_PRIORITY,
            crate::events::activate::NOT_CONTROLLER,
            crate::events::activate::SORCERY_TIMING,
            crate::events::activate::TAP_SYMBOL_ON_TAPPED,
            crate::events::activate::UNTAP_SYMBOL_ON_UNTAPPED,
            crate::events::activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD,
            crate::events::activate::ONCE_EACH_TURN,
            crate::events::activate::ONCE,
            crate::events::activate::ONLY_IF,
        ] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
    #[test]
    fn cast_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [
            crate::events::cast::NO_PRIORITY,
            crate::events::cast::NOT_IN_HAND,
            crate::events::cast::NOT_OWNED,
            crate::events::cast::NOT_A_LAND,
            crate::events::cast::SORCERY_TIMING,
        ] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
    #[test]
    fn deal_damage_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [crate::events::deal_damage::ZERO_DAMAGE] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
    #[test]
    fn declare_blocker_restriction_ids_are_unique_across_declare_rules() {
        let mut seen = HashSet::new();
        for id in [
            crate::events::declare_blocker::NOT_A_CREATURE,
            crate::events::declare_blocker::NOT_CONTROLLED,
            crate::events::declare_blocker::TAPPED,
            events::attack::NOT_A_CREATURE,
            events::attack::NOT_CONTROLLED,
            events::attack::TAPPED,
            events::attack::SUMMONING_SICK,
        ] {
            assert!(seen.insert(id), "duplicate restriction id: {id:?}");
        }
    }
    #[test]
    fn opening_hand_action_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [crate::events::opening_hand_action::NOT_IN_OPENING_HAND] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
    #[test]
    fn play_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [
            crate::events::play::NO_PRIORITY,
            crate::events::play::NOT_IN_HAND,
            crate::events::play::NOT_A_LAND_CARD,
            crate::events::play::NOT_MAIN_PHASE,
            crate::events::play::STACK_NOT_EMPTY,
            crate::events::play::NOT_OWNED,
            crate::events::play::NOT_OWN_TURN,
            crate::events::play::NO_LAND_PLAYS_LEFT,
        ] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
}
