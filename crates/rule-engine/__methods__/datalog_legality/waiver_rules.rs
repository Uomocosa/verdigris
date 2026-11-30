use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;

pub fn waiver_rules<E: Event>(
    answers: &rules::Rules,
    event: &E,
    id: rules::RestrictionId,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    event_name: &'static str,
    rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<(), legality::TranslationError> {
    for arg in E::args() {
        for reference in [
            rules::ArgRef::Arg(*arg),
            rules::ArgRef::ControllerOf(*arg),
            rules::ArgRef::OwnerOf(*arg),
        ] {
            let Some(source) = answers.resolve(reference, event).and_then(|value| match value {
                rules::ArgValue::Entity(found) => Some(found),
                rules::ArgValue::Player(found) => Some(*found),
                rules::ArgValue::Entities(_)
                | rules::ArgValue::Amount(_)
                | rules::ArgValue::Event(_) => None,
            }) else {
                continue;
            };
            for change in answers.changes(source, rules::Target::Restriction(id)) {
                let (change_holder, when) = match &change {
                    rules::Change::AsThough { holder } => (*holder, None),
                    rules::Change::Allow { holder, when } => (*holder, Some(when)),
                    _ => continue,
                };
                if change_holder != reference {
                    continue;
                }
                let Some(scope) =
                    legality::DatalogLegality::source_scope(card, holder, &change_holder)
                else {
                    continue;
                };
                match when {
                    None => {
                        let mut emitted = Rule {
                            head: Atom {
                                rel: legality::DatalogLegality::WAIVED,
                                terms: vec![
                                    Term::Val(Value::Sym(event_name)),
                                    Term::Var(legality::DatalogLegality::CARD_VAR),
                                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                                    Term::Val(Value::Sym(id.card)),
                                ],
                            },
                            body: vec![Literal::Pos(candidate.clone())],
                        };
                        legality::DatalogLegality::scope_rule(&mut emitted, scope, source);
                        rules.push(emitted);
                    }
                    Some(condition) => {
                        let mut scratch = Vec::new();
                        let mut scratch_next = *next_hold;
                        let root = match legality::DatalogLegality::translate_holds(
                            &condition.bind(event),
                            card,
                            holder,
                            legality::DatalogLegality::CARD_VAR,
                            candidate,
                            &mut scratch,
                            &mut scratch_next,
                        ) {
                            Ok(root) => root,
                            Err(
                                legality::TranslationError::Untranslatable(_)
                                | legality::TranslationError::TooManyConditions(_),
                            ) => {
                                continue;
                            }
                            Err(engine) => return Err(engine),
                        };
                        for held in &mut scratch {
                            legality::DatalogLegality::scope_rule(held, scope, source);
                        }
                        rules.append(&mut scratch);
                        *next_hold = scratch_next;
                        let mut emitted = Rule {
                            head: Atom {
                                rel: legality::DatalogLegality::WAIVED,
                                terms: vec![
                                    Term::Val(Value::Sym(event_name)),
                                    Term::Var(legality::DatalogLegality::CARD_VAR),
                                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                                    Term::Val(Value::Sym(id.card)),
                                ],
                            },
                            body: vec![Literal::Pos(candidate.clone()), Literal::Pos(root)],
                        };
                        legality::DatalogLegality::scope_rule(&mut emitted, scope, source);
                        rules.push(emitted);
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use vocabulary::rules::traits::event::Event;

    use super::waiver_rules;
    use crate::testing;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([TEST_BATTLE_FERVOR, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let event = events::Attack { attacker: *bears };
            let mut added = Vec::new();
            let mut next_hold = 0;
            waiver_rules(
                answers,
                &event,
                events::attack::SUMMONING_SICK,
                &testing::attack_candidate(),
                &rules::ArgRef::Arg(events::Attack::ATTACKER),
                &rules::ArgRef::Arg(events::Attack::ATTACKER),
                *events::Attack::ID,
                &mut added,
                &mut next_hold,
            )
            .unwrap();
            assert_eq!(
                added.iter().filter(|rule| *rule.head.rel == "waived").count(),
                1,
                "the fervor's as-though waiver is the only waiver of summoning sickness here"
            );
            assert_eq!(next_hold, 0, "an unconditional waiver adds no holds rules");
            assert_eq!(
                events::Attack::restrictions().len(),
                4,
                "Attack gained a restriction; this waiver may need another id"
            );
        })
        .unwrap();
        Ok(())
    }
}
