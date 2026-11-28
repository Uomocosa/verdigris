use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Rule;

use crate::legality;

pub fn program_for(ruleset: &legality::Ruleset, event: &'static str) -> Option<Program> {
    let mut rules = ruleset.base.get(event).cloned().unwrap_or_default();
    let mut next_hold: usize = 0;
    let remap_atom = |atom: &Atom, offset: usize| {
        let found =
            legality::DatalogLegality::HOLDS_NAMES.iter().position(|name| Rel(name) == atom.rel);
        found
            .and_then(|index| offset.checked_add(index))
            .and_then(|fresh| legality::DatalogLegality::HOLDS_NAMES.get(fresh).copied())
            .map_or_else(
                || atom.clone(),
                |name| Atom {
                    rel: Rel(name),
                    terms: atom.terms.clone(),
                },
            )
    };
    let remap_rule = |rule: &Rule, offset: usize| Rule {
        head: remap_atom(&rule.head, offset),
        body: rule
            .body
            .iter()
            .map(|literal| match literal {
                Literal::Pos(atom) => Literal::Pos(remap_atom(atom, offset)),
                Literal::Neg(atom) => Literal::Neg(remap_atom(atom, offset)),
                Literal::Cmp(left, operator, right) => Literal::Cmp(*left, *operator, *right),
                Literal::Count { output, body } => Literal::Count {
                    output,
                    body: body.iter().map(|atom| remap_atom(atom, offset)).collect(),
                },
            })
            .collect(),
    };
    for fragments in ruleset.cards.values() {
        for fragment in fragments {
            if fragment.event != event {
                continue;
            }
            let end = next_hold.checked_add(fragment.holds_used)?;
            if end > legality::DatalogLegality::HOLDS_NAMES.len() {
                return None;
            }
            for rule in &fragment.rules {
                rules.push(remap_rule(rule, next_hold));
            }
            next_hold = end;
        }
    }
    Some(Program { rules }.canonical())
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use vocabulary::rules::traits::event::Event;

    use super::program_for;

    #[test]
    fn test_usage() {
        let ruleset = legality::Ruleset::default();
        let program = program_for(&ruleset, *events::Play::ID).unwrap();
        assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
        assert!(program.rules.iter().any(|rule| *rule.head.rel == "violates"));
        let empty = program_for(&ruleset, "no/such-event").unwrap();
        assert_eq!(empty.rules, Vec::<frogmyr::Rule>::new());
        let full = legality::CompiledCardRules {
            event: *events::Play::ID,
            rules: vec![legality::DatalogLegality::candidate_for::<events::Play>()],
            holds_used: legality::DatalogLegality::HOLDS_NAMES.len() + 1,
            inputs: Vec::new(),
        };
        let mut crowded = legality::Ruleset::default();
        crowded.compile_source(bevy::prelude::Entity::PLACEHOLDER, full);
        assert_eq!(program_for(&crowded, *events::Play::ID), None);
    }
}
