use frogmyr::Program;

use crate::legality;

pub fn program_for(ruleset: &legality::Ruleset, event: &'static str) -> Option<Program> {
    let mut rules = ruleset.base.get(event).cloned().unwrap_or_default();
    let mut next_hold: usize = rules
        .iter()
        .filter_map(|rule| rule.head.rel.strip_prefix("holds_")?.parse::<usize>().ok())
        .max()
        .map_or(0, |used| used.saturating_add(1));
    for fragments in ruleset.cards.values() {
        for fragment in fragments {
            if fragment.event != event {
                continue;
            }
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

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use frogmyr::Literal;
    use frogmyr::Rule;
    use frogmyr::Term;
    use frogmyr::Value;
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
        let all = ruleset.program_for_all();
        assert!(
            all.is_some(),
            "the combined program over four events must exist"
        );
        let all = all.unwrap();
        let ids = [
            *events::Play::ID,
            *events::Cast::ID,
            *events::Attack::ID,
            *events::DeclareBlocker::ID,
        ];
        for event in ids {
            assert!(
                all.rules.iter().any(|rule| {
                    *rule.head.rel == "candidate"
                        && rule.head.terms.first() == Some(&Term::Val(Value::Sym(event)))
                }),
                "combined program has no candidate rule for {event}"
            );
        }
        let fragment = legality::CompiledCardRules {
            event: ids[0],
            rules: vec![Rule {
                head: legality::DatalogLegality::holds_head(0).unwrap(),
                body: vec![Literal::Pos(
                    legality::DatalogLegality::candidate_for::<events::Play>().head,
                )],
            }],
            holds_used: 1,
            inputs: Vec::new(),
        };
        let mut four = legality::Ruleset::default();
        for (index, event) in ids.into_iter().enumerate() {
            let mut copied = fragment.clone();
            copied.event = event;
            let bits = u64::try_from(index).unwrap_or_default() + 1;
            four.compile_source(bevy::prelude::Entity::from_bits(bits), copied);
        }
        let combined = four.program_for_all().unwrap();
        for index in 0..ids.len() {
            let name = legality::DatalogLegality::HOLDS_NAMES[index];
            assert_eq!(
                combined.rules.iter().filter(|rule| *rule.head.rel == name).count(),
                1,
                "{name} must occur once, not once per event"
            );
        }
        let full = legality::CompiledCardRules {
            event: *events::Play::ID,
            rules: vec![legality::DatalogLegality::candidate_for::<events::Play>()],
            holds_used: legality::DatalogLegality::HOLDS_NAMES.len() + 1,
            inputs: Vec::new(),
        };
        let mut crowded = legality::Ruleset::default();
        crowded.compile_source(bevy::prelude::Entity::PLACEHOLDER, full);
        assert_eq!(program_for(&crowded, *events::Play::ID), None);
        let mut pair = legality::Ruleset::default();
        for bits in [1_u64, 2] {
            pair.compile_source(
                bevy::prelude::Entity::from_bits(bits),
                legality::CompiledCardRules {
                    event: *events::Play::ID,
                    rules: vec![Rule {
                        head: legality::DatalogLegality::holds_head(0).unwrap(),
                        body: vec![Literal::Pos(
                            legality::DatalogLegality::candidate_for::<events::Play>().head,
                        )],
                    }],
                    holds_used: 1,
                    inputs: Vec::new(),
                },
            );
        }
        for program in [
            program_for(&pair, *events::Play::ID).unwrap(),
            pair.program_for_all().unwrap(),
        ] {
            for index in 0..2 {
                let name = legality::DatalogLegality::HOLDS_NAMES[index];
                assert_eq!(
                    program.rules.iter().filter(|rule| *rule.head.rel == name).count(),
                    1,
                    "{name} must occur once in both programs"
                );
            }
        }
    }
}
