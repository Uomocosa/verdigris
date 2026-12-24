use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;

pub fn candidate_for<E: DatalogEvent>() -> Vec<Rule> {
    let literal_for = |kind: datalog::ColumnKind, var: &'static str| -> Literal {
        match kind {
            datalog::ColumnKind::Player => Literal::Pos(Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![Term::Var(var)],
            }),
            datalog::ColumnKind::Zone => Literal::Pos(Atom {
                rel: datalog::Solver::ZONE_NAME,
                terms: vec![Term::Var(var), Term::Var("Z")],
            }),
            datalog::ColumnKind::Object
            | datalog::ColumnKind::ObjectOrPlayer
            | datalog::ColumnKind::AbilityOf => Literal::Pos(Atom {
                rel: datalog::Solver::OBJECT,
                terms: vec![Term::Var(var)],
            }),
        }
    };
    let expand = |kind: datalog::ColumnKind| -> Vec<datalog::ColumnKind> {
        match kind {
            datalog::ColumnKind::ObjectOrPlayer => {
                vec![datalog::ColumnKind::Object, datalog::ColumnKind::Player]
            }
            other => vec![other],
        }
    };
    let mut rules = Vec::new();
    for x_kind in expand(E::X.kind) {
        for y_kind in expand(E::Y.kind) {
            let mut head_terms = vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
            ];
            if E::ABILITY.is_some() {
                head_terms.push(Term::Var(datalog::Solver::ABILITY_VAR));
            }
            let mut body = vec![
                literal_for(x_kind, datalog::Solver::X_VAR),
                literal_for(y_kind, datalog::Solver::Y_VAR),
            ];
            if E::ABILITY.is_some() {
                body.push(Literal::Pos(Atom {
                    rel: datalog::Solver::ACTIVATED_ABILITY,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Var(datalog::Solver::ABILITY_VAR),
                    ],
                }));
            }
            rules.push(Rule {
                head: Atom {
                    rel: Rel("candidate"),
                    terms: head_terms,
                },
                body,
            });
        }
    }
    rules.extend(E::extra_rules());
    rules
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::rules;

    use super::candidate_for;

    #[test]
    fn test_usage() {
        let (x, y) = (datalog::Solver::X_VAR, datalog::Solver::Y_VAR);
        let (o, p) = (datalog::Solver::OBJECT, datalog::Solver::PLAYER_FACT);
        #[rustfmt::skip]
        let rule = |id: &'static str, x_rel: Rel, y_rel: Rel| Rule { head: Atom { rel: Rel("candidate"), terms: vec![Term::Val(Value::Sym(id)), Term::Var(x), Term::Var(y)] }, body: vec![Literal::Pos(Atom { rel: x_rel, terms: vec![Term::Var(x)] }), Literal::Pos(Atom { rel: y_rel, terms: vec![Term::Var(y)] })] };
        #[rustfmt::skip]
        let zone_rule = |id: &'static str| { let mut generated = rule(id, o, o); generated.body[1] = Literal::Pos(Atom { rel: datalog::Solver::ZONE_NAME, terms: vec![Term::Var(y), Term::Var("Z")] }); generated };
        #[rustfmt::skip]
        let activate_rule = |id: &'static str| { let mut generated = rule(id, o, p); generated.head.terms.push(Term::Var(datalog::Solver::ABILITY_VAR)); generated.body.push(Literal::Pos(Atom { rel: datalog::Solver::ACTIVATED_ABILITY, terms: vec![Term::Var(x), Term::Var(datalog::Solver::ABILITY_VAR)] })); generated };
        #[rustfmt::skip]
        let no_verdict_head = |rules: &[Rule]| rules.iter().all(|rule| *rule.head.rel != "violates" && *rule.head.rel != "waived");
        macro_rules! check {
            ($event:ty, $x_rel:expr, $y_rel:expr) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![rule(*<$event as Event>::ID, $x_rel, $y_rel)]
                );
                assert!(no_verdict_head(&<$event as DatalogEvent>::extra_rules()));
            }};
            ($event:ty, zone) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![zone_rule(*<$event as Event>::ID)]
                );
                assert!(no_verdict_head(&<$event as DatalogEvent>::extra_rules()));
            }};
            ($event:ty, activated) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![activate_rule(*<$event as Event>::ID)]
                );
                assert!(no_verdict_head(&<$event as DatalogEvent>::extra_rules()));
            }};
            ($event:ty, become_target) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![
                        rule(*<$event as Event>::ID, o, o),
                        rule(*<$event as Event>::ID, p, o)
                    ]
                );
                assert!(no_verdict_head(&<$event as DatalogEvent>::extra_rules()));
            }};
        }
        check!(events::AbilityContext, o, p);
        check!(events::Activate, activated);
        check!(events::AddPhase, o, p);
        check!(events::AddTurn, o, o);
        check!(events::AssignCombatDamage, o, o);
        check!(events::Attach, o, o);
        check!(events::Attack, o, p);
        check!(events::BecomeBlocked, o, o);
        check!(events::BecomeBlocking, o, o);
        check!(events::BecomeColor, o, o);
        check!(events::BecomeDesignation, o, o);
        check!(events::LinkObjects, o, o);
        check!(events::Pair, o, o);
        check!(events::BecomeTarget, become_target);
        check!(events::BecomeUnblocked, o, o);
        check!(events::BeginTheGameOnTheBattlefield, o, p);
        check!(events::Cast, o, p);
        check!(events::Counter, o, o);
        check!(events::Create, o, p);
        check!(events::DealDamage, o, o);
        check!(events::DeclareAttackers, o, p);
        check!(events::DeclareBlocker, o, o);
        check!(events::DeclareBlockers, o, p);
        check!(events::Destroy, o, o);
        check!(events::Discard, o, p);
        check!(events::Draw, o, o);
        check!(events::DrawFromEmptyLibrary, o, p);
        check!(events::GainControl, o, p);
        check!(events::GainKeyword, o, o);
        check!(events::GainLife, o, o);
        check!(events::JoinCombatDamageStep, o, p);
        check!(events::LoseGame, o, p);
        check!(events::IncreaseSpeed, o, o);
        check!(events::LoseLife, o, o);
        check!(events::LoseUnspentMana, o, p);
        check!(events::Mill, o, o);
        check!(events::ModifyPowerToughness, o, o);
        check!(events::MoveToZone, zone);
        assert_eq!(
            candidate_for::<events::Play>(),
            vec![rule(*events::Play::ID, o, p)]
        );
        check!(events::PutCounters, o, o);
        check!(events::Regenerate, o, o);
        check!(events::RegenerationApplied, o, o);
        check!(events::RemoveCounters, o, o);
        check!(events::RemoveDamage, o, o);
        check!(events::Sacrifice, o, o);
        check!(events::SetLifeTotal, o, o);
        check!(events::Tap, o, o);
        check!(events::Transform, o, o);
        check!(events::Convert, o, o);
        check!(events::Untap, o, o);
        check!(events::WinGame, o, p);
        check!(rules::Hooked<events::OpeningHandAction>, o, o);
    }

    #[test]
    fn apply_modification_candidates_cover_objects_and_players() {
        let rules = candidate_for::<events::ApplyModification>();
        assert_eq!(
            rules.len(),
            2,
            "611.2a: the target is an object or a player"
        );
        assert!(rules.iter().any(|rule| matches!(
            rule.body.first(),
            Some(Literal::Pos(atom)) if atom.rel == datalog::Solver::PLAYER_FACT
        )));
    }
}
