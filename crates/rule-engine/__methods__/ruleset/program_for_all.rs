use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Rule;

use crate::events;
use crate::legality;
use vocabulary::rules::traits::event::Event;

pub fn program_for_all(ruleset: &legality::Ruleset) -> Option<Program> {
    let mut rules = Vec::new();
    for event in [
        *events::Play::ID,
        *events::Cast::ID,
        *events::Attack::ID,
        *events::DeclareBlocker::ID,
    ] {
        rules.extend(ruleset.base.get(event).cloned().unwrap_or_default());
    }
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
    let mut next_hold: usize = 0;
    for fragments in ruleset.cards.values() {
        for fragment in fragments {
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

// no test_usage necessary
