use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::effects;
use crate::events;
use crate::rules;

pub fn compile_card_waivers<E: Event>(
    answers: &rules::Rules,
    source: bevy::prelude::Entity,
    modifications: &[effects::Modification],
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    restriction_ids: Vec<rules::RestrictionId>,
    compiled: &mut Vec<Rule>,
    next_hold: &mut usize,
    inputs: &mut Vec<(rules::Target, rules::Change)>,
) -> Result<(), datalog::TranslationError> {
    let is_activation = E::ID == events::Activate::ID;
    let waiver_head = |id: rules::RestrictionId| Atom {
        rel: if is_activation {
            datalog::Solver::WAIVED_ACTIVATE
        } else {
            datalog::Solver::WAIVED
        },
        terms: if is_activation {
            vec![
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
                Term::Var(datalog::Solver::ABILITY_VAR),
                Term::Val(Value::Sym(id.card)),
            ]
        } else {
            vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
                Term::Val(Value::Sym(id.card)),
            ]
        },
    };
    for id in rules::Rules::base_restrictions::<E>()
        .iter()
        .filter(|restriction| !restriction.unwaivable)
        .map(|restriction| restriction.id)
        .chain(restriction_ids)
    {
        for change in answers.changes_among(source, modifications, rules::Target::Restriction(id)) {
            match change.clone() {
                rules::Change::AsThough {
                    holder: change_holder,
                } => {
                    let Some(scope) = datalog::Solver::source_scope(card, holder, &change_holder)
                    else {
                        continue;
                    };
                    inputs.push((rules::Target::Restriction(id), change));
                    let body = vec![Literal::Pos(candidate.clone())];
                    compiled.push({
                        let mut rule = Rule {
                            head: waiver_head(id),
                            body,
                        };
                        datalog::Solver::scope_rule(&mut rule, scope, source);
                        rule
                    });
                }
                rules::Change::Allow {
                    holder: change_holder,
                    when,
                } => {
                    let Some(scope) = datalog::Solver::source_scope(card, holder, &change_holder)
                    else {
                        continue;
                    };
                    let mut scratch = Vec::new();
                    let mut scratch_next = *next_hold;
                    let root = datalog::Solver::translate_holds(
                        &datalog::Solver::bind_legality_shape(&when),
                        card,
                        holder,
                        datalog::Solver::X_VAR,
                        candidate,
                        &mut scratch,
                        &mut scratch_next,
                    )?;
                    for rule in &mut scratch {
                        datalog::Solver::scope_rule(rule, scope, source);
                    }
                    compiled.append(&mut scratch);
                    *next_hold = scratch_next;
                    inputs.push((rules::Target::Restriction(id), change));
                    let body = vec![Literal::Pos(candidate.clone()), Literal::Pos(root)];
                    compiled.push({
                        let mut rule = Rule {
                            head: waiver_head(id),
                            body,
                        };
                        datalog::Solver::scope_rule(&mut rule, scope, source);
                        rule
                    });
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;

    use super::compile_card_waivers;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([TEST_BATTLE_FERVOR, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let candidate = datalog::Solver::candidate_for::<events::Attack>()[0].head.clone();
            let (card, holder) = (events::Attack::X.arg, events::Attack::Y.arg);
            let mut compiled = Vec::new();
            let mut next_hold: usize = 0;
            let mut inputs = Vec::new();
            compile_card_waivers::<events::Attack>(
                &answers.rules,
                *bears,
                &answers.rules.mods(*bears),
                &card,
                &holder,
                &candidate,
                Vec::new(),
                &mut compiled,
                &mut next_hold,
                &mut inputs,
            )
            .unwrap();
            assert_eq!(
                compiled.iter().filter(|rule| *rule.head.rel == "waived").count(),
                1,
                "the fervor's as-though waiver is the only waiver of summoning sickness here"
            );
            assert_eq!(next_hold, 0, "an unconditional waiver adds no holds rules");
        })
        .unwrap();
        Ok(())
    }
}
