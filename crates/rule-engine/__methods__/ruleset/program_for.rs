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
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use frogmyr::Atom;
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

    #[test]
    fn translated_bases_do_not_share_holds_names() {
        let mut staged = legality::Ruleset::default();
        let play_candidate = legality::DatalogLegality::candidate_for::<events::Play>();
        let attack_candidate = legality::DatalogLegality::candidate_for::<events::Attack>();
        let (play_card, play_holder) =
            legality::DatalogLegality::event_refs::<events::Play>().unwrap();
        let (attack_card, attack_holder) =
            legality::DatalogLegality::event_refs::<events::Attack>().unwrap();
        let mut play_base = Vec::new();
        let mut play_next = 0;
        let play_root = legality::DatalogLegality::translate_holds(
            &legality::DatalogLegality::bind_legality_shape(&rules::has_priority(
                events::Play::PLAYER,
            )),
            &play_card,
            &play_holder,
            legality::DatalogLegality::CARD_VAR,
            &play_candidate.head,
            &mut play_base,
            &mut play_next,
        )
        .unwrap();
        let mut attack_base = Vec::new();
        let mut attack_next = 0;
        let attack_root = legality::DatalogLegality::translate_holds(
            &legality::DatalogLegality::bind_legality_shape(
                &rules::has::<cards::Creature>().of(events::Attack::ATTACKER),
            ),
            &attack_card,
            &attack_holder,
            legality::DatalogLegality::CARD_VAR,
            &attack_candidate.head,
            &mut attack_base,
            &mut attack_next,
        )
        .unwrap();
        assert_eq!(*play_root.rel, "holds_0");
        assert_eq!(*attack_root.rel, "holds_0");
        assert_eq!(play_next, 1);
        assert_eq!(attack_next, 1);
        for (candidate, root, event, base) in [
            (
                &play_candidate,
                play_root,
                *events::Play::ID,
                &mut play_base,
            ),
            (
                &attack_candidate,
                attack_root,
                *events::Attack::ID,
                &mut attack_base,
            ),
        ] {
            base.push(Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: vec![
                        Term::Val(Value::Sym(event)),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym("probe")),
                    ],
                },
                body: vec![Literal::Pos(candidate.head.clone()), Literal::Neg(root)],
            });
        }
        staged.base.insert(*events::Play::ID, play_base);
        staged.base.insert(*events::Attack::ID, attack_base);
        staged.base.insert(*events::Cast::ID, Vec::new());
        staged.base.insert(*events::DeclareBlocker::ID, Vec::new());
        staged.base.insert(*events::BecomeTarget::ID, Vec::new());
        staged.base.insert(*events::Discard::ID, Vec::new());
        let combined = staged.program_for_all().unwrap();
        for name in ["holds_0", "holds_1"] {
            assert_eq!(
                combined.rules.iter().filter(|rule| *rule.head.rel == name).count(),
                1,
                "{name} must occur once after per-event partitioning"
            );
        }
        let mut referenced = std::collections::BTreeMap::new();
        for rule in combined.rules.iter().filter(|rule| *rule.head.rel == "violates") {
            let Term::Val(Value::Sym(event)) = &rule.head.terms[0] else {
                continue;
            };
            let holds = rule.body.iter().find_map(|literal| match literal {
                Literal::Neg(atom) if *atom.rel != "waived" => Some(*atom.rel),
                _ => None,
            });
            referenced.insert(*event, holds);
        }
        assert_eq!(referenced.len(), 2);
        assert_ne!(
            referenced[*events::Play::ID],
            referenced[*events::Attack::ID]
        );
    }
}
