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
            ($event:ty, object_object) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![rule(*<$event as Event>::ID, o, o)]
                );
                assert!(no_verdict_head(&<$event as DatalogEvent>::extra_rules()));
            }};
            ($event:ty, object_player) => {{
                assert_eq!(
                    candidate_for::<$event>(),
                    vec![rule(*<$event as Event>::ID, o, p)]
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
        check!(events::AbilityContext, object_player);
        check!(events::Activate, activated);
        check!(events::AddPhase, object_player);
        check!(events::AddTurn, object_object);
        check!(events::AssignCombatDamage, object_object);
        check!(events::Attach, object_object);
        check!(events::Attack, object_player);
        check!(events::BecomeBlocked, object_object);
        check!(events::BecomeBlocking, object_object);
        check!(events::BecomeColor, object_object);
        check!(events::BecomeDesignation, object_object);
        check!(events::BecomeTarget, become_target);
        check!(events::BecomeUnblocked, object_object);
        check!(events::BeginTheGameOnTheBattlefield, object_player);
        check!(events::Cast, object_player);
        check!(events::Counter, object_object);
        check!(events::Create, object_player);
        check!(events::DealDamage, object_object);
        check!(events::DeclareAttackers, object_player);
        check!(events::DeclareBlocker, object_object);
        check!(events::DeclareBlockers, object_player);
        check!(events::Destroy, object_object);
        check!(events::Discard, object_player);
        check!(events::Draw, object_object);
        check!(events::DrawFromEmptyLibrary, object_player);
        check!(events::GainControl, object_player);
        check!(events::GainKeyword, object_object);
        check!(events::GainLife, object_object);
        check!(events::JoinCombatDamageStep, object_player);
        check!(events::LoseGame, object_player);
        check!(events::LoseLife, object_object);
        check!(events::LoseUnspentMana, object_player);
        check!(events::Mill, object_object);
        check!(events::ModifyPowerToughness, object_object);
        check!(events::MoveToZone, zone);
        assert_eq!(
            candidate_for::<events::Play>(),
            vec![rule(*events::Play::ID, o, p)]
        );
        check!(events::PutCounters, object_object);
        check!(events::Regenerate, object_object);
        check!(events::RegenerationApplied, object_object);
        check!(events::RemoveCounters, object_object);
        check!(events::RemoveDamage, object_object);
        check!(events::Sacrifice, object_object);
        check!(events::SetLifeTotal, object_object);
        check!(events::Tap, object_object);
        check!(events::Untap, object_object);
        check!(events::WinGame, object_player);
        check!(rules::Hooked<events::OpeningHandAction>, object_object);
    }
}
