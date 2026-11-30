use frogmyr::Rule;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality_rules;

pub fn registry_base<E: Event>() -> Vec<Rule> {
    let mut rules = Vec::new();
    if E::ID == events::Play::ID {
        rules.extend(legality_rules::r305_1_play::r305_1_play());
        rules.extend(legality_rules::r305_2_land_plays::r305_2_land_plays());
        rules.extend(legality_rules::r305_3_own_turn::r305_3_own_turn());
    } else if E::ID == events::Cast::ID {
        rules.extend(legality_rules::r601_2a_cast::r601_2a_cast());
    } else if E::ID == events::Attack::ID {
        rules.extend(legality_rules::r508_1a_declare_attackers::r508_1a_declare_attackers());
    } else if E::ID == events::DeclareBlocker::ID {
        rules.extend(legality_rules::r509_1a_declare_blockers::r509_1a_declare_blockers());
    }
    rules
}

#[cfg(test)]
mod tests {
    use crate::events;
    use vocabulary::rules::traits::event::Event;

    use super::registry_base;

    #[test]
    fn test_usage() {
        let rules = registry_base::<events::Play>();
        assert_eq!(
            rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
            events::Play::restrictions().len(),
            "one hand-written violates rule per Play restriction"
        );
        assert!(registry_base::<events::Attack>().iter().any(|rule| *rule.head.rel == "candidate"));
    }
}
