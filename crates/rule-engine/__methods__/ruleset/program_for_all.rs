use frogmyr::Program;

use crate::events;
use crate::legality;
use vocabulary::rules::traits::event::Event;

pub fn program_for_all(ruleset: &legality::Ruleset) -> Option<Program> {
    let mut rules = Vec::new();
    let mut next_hold: usize = 0;
    for event in [
        *events::Play::ID,
        *events::Cast::ID,
        *events::Attack::ID,
        *events::DeclareBlocker::ID,
    ] {
        let base = ruleset.base.get(event).cloned().unwrap_or_default();
        let used: usize = base
            .iter()
            .filter_map(|rule| rule.head.rel.strip_prefix("holds_")?.parse::<usize>().ok())
            .max()
            .map_or(0, |used| used.saturating_add(1));
        let end = next_hold.checked_add(used)?;
        if end > legality::DatalogLegality::HOLDS_NAMES.len() {
            return None;
        }
        rules.extend(legality::Ruleset::remap_fragment_rules(&base, next_hold));
        next_hold = end;
    }
    for fragments in ruleset.cards.values() {
        for fragment in fragments {
            let end = next_hold.checked_add(fragment.holds_used)?;
            if end > legality::DatalogLegality::HOLDS_NAMES.len() {
                return None;
            }
            rules.extend(legality::Ruleset::remap_fragment_rules(
                &fragment.rules,
                next_hold,
            ));
            next_hold = end;
        }
    }
    Some(Program { rules }.canonical())
}

// no test_usage necessary
