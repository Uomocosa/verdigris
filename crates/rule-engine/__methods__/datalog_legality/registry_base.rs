use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality;
use crate::legality_rules;

pub fn registry_base<E: Event>() -> Vec<Rule> {
    let mut rules = Vec::new();
    if E::ID == events::Attack::ID
        || E::ID == events::Play::ID
        || E::ID == events::Cast::ID
        || E::ID == events::DeclareBlocker::ID
        || E::ID == events::AssignCombatDamage::ID
    {
        let candidate = legality::DatalogLegality::candidate_for::<E>();
        let Some((card, holder)) = legality::DatalogLegality::event_refs::<E>() else {
            return rules;
        };
        let mut next_hold = 0;
        for restriction in legality::DatalogLegality::restrictions_for::<E>() {
            let mut scratch = Vec::new();
            let mut scratch_next = next_hold;
            let Ok(root) = legality::DatalogLegality::translate_holds(
                &legality::DatalogLegality::bind_legality_shape(&restriction.condition),
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR,
                &candidate.head,
                &mut scratch,
                &mut scratch_next,
            ) else {
                continue;
            };
            rules.append(&mut scratch);
            next_hold = scratch_next;
            let mut body = vec![Literal::Pos(candidate.head.clone()), Literal::Neg(root)];
            if !restriction.unwaivable {
                body.push(Literal::Neg(Atom {
                    rel: legality::DatalogLegality::WAIVED,
                    terms: vec![
                        Term::Val(Value::Sym(*E::ID)),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym(restriction.id.card)),
                    ],
                }));
            }
            rules.push(Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: vec![
                        Term::Val(Value::Sym(*E::ID)),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym(restriction.id.card)),
                    ],
                },
                body,
            });
        }
    } else if E::ID == events::BecomeTarget::ID {
        rules.extend(legality_rules::r601_2c_become_target::r601_2c_become_target());
    } else if E::ID == events::Discard::ID {
        rules.extend(legality_rules::r701_9a_discard::r701_9a_discard());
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
        assert_eq!(
            registry_base::<events::Play>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            8,
            "one translated violates rule per Play restriction"
        );
        assert_eq!(
            registry_base::<events::Attack>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            4,
            "one translated violates rule per Attack restriction"
        );
        assert_eq!(
            registry_base::<events::Cast>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            5,
            "one translated violates rule per Cast restriction"
        );
        assert_eq!(
            registry_base::<events::DeclareBlocker>()
                .iter()
                .filter(|rule| *rule.head.rel == "violates")
                .count(),
            3,
            "one translated violates rule per DeclareBlocker restriction"
        );
        let become_target = registry_base::<events::BecomeTarget>();
        assert_eq!(
            become_target.iter().filter(|rule| *rule.head.rel == "violates").count(),
            events::BecomeTarget::restrictions().len(),
            "BecomeTarget has no base restrictions, only the player-target candidate rule"
        );
        assert!(
            become_target.iter().any(|rule| *rule.head.rel == "candidate"),
            "player targets have player facts, not object facts"
        );
        let discard = registry_base::<events::Discard>();
        assert_eq!(
            discard.iter().filter(|rule| *rule.head.rel == "violates").count(),
            events::Discard::restrictions().len(),
            "Discard has no base restrictions, only the player-source candidate rule"
        );
        assert!(
            discard.iter().any(|rule| *rule.head.rel == "candidate"),
            "the discard source is a player, who has no object fact"
        );
    }
}
