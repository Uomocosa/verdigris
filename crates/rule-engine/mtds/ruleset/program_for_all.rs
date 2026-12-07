use frogmyr::Program;

use crate::events;
use crate::legality;
use vocabulary::logic::event::Event;

pub fn program_for_all(ruleset: &legality::Ruleset) -> Program {
    let mut rules = Vec::new();
    let mut next_hold: usize = 0;
    for event in [
        *events::Play::ID,
        *events::Cast::ID,
        *events::Attack::ID,
        *events::DeclareBlocker::ID,
        *events::MoveToZone::ID,
    ] {
        let base = ruleset.base.get(event).cloned().unwrap_or_default();
        let used: usize = base
            .iter()
            .filter_map(|rule| legality::DatalogLegality::holds_index(rule.head.rel))
            .max()
            .map_or(0, |used| used.saturating_add(1));
        rules.extend(legality::Ruleset::remap_fragment_rules(&base, next_hold));
        next_hold = next_hold.saturating_add(used);
    }
    for fragments in ruleset.cards.values() {
        for fragment in fragments {
            rules.extend(legality::Ruleset::remap_fragment_rules(
                &fragment.rules,
                next_hold,
            ));
            next_hold = next_hold.saturating_add(fragment.holds_used);
        }
    }
    Program { rules }.canonical()
}

// no test_usage necessary
