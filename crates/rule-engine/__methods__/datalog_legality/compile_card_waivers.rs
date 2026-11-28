use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn compile_card_waivers<E: Event>(
    answers: &rules::Rules,
    source: bevy::prelude::Entity,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    restriction_ids: Vec<rules::RestrictionId>,
    compiled: &mut Vec<Rule>,
    next_hold: &mut usize,
    inputs: &mut Vec<(rules::Target, rules::Change)>,
) {
    for id in E::restrictions().iter().map(|restriction| restriction.id).chain(restriction_ids) {
        for change in answers.changes(source, rules::Target::Restriction(id)) {
            match change.clone() {
                rules::Change::AsThough {
                    holder: change_holder,
                } => {
                    let Some(tie) =
                        legality::DatalogLegality::source_tie(card, holder, &change_holder)
                    else {
                        continue;
                    };
                    inputs.push((rules::Target::Restriction(id), change));
                    let mut body = vec![Literal::Pos(candidate.clone())];
                    body.extend(tie);
                    compiled.push(Rule {
                        head: Atom {
                            rel: legality::DatalogLegality::WAIVED,
                            terms: vec![
                                Term::Val(Value::Sym(*E::ID)),
                                Term::Var(legality::DatalogLegality::CARD_VAR),
                                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                                Term::Val(Value::Sym(*id)),
                            ],
                        },
                        body,
                    });
                }
                rules::Change::Allow {
                    holder: change_holder,
                    when,
                } => {
                    let Some(tie) =
                        legality::DatalogLegality::source_tie(card, holder, &change_holder)
                    else {
                        continue;
                    };
                    let mut scratch = Vec::new();
                    let mut scratch_next = *next_hold;
                    let Ok(root) = legality::DatalogLegality::translate_holds(
                        &legality::DatalogLegality::bind_legality_shape(&when),
                        card,
                        holder,
                        legality::DatalogLegality::CARD_VAR,
                        candidate,
                        &mut scratch,
                        &mut scratch_next,
                    ) else {
                        continue;
                    };
                    compiled.append(&mut scratch);
                    *next_hold = scratch_next;
                    inputs.push((rules::Target::Restriction(id), change));
                    let mut body = vec![Literal::Pos(candidate.clone()), Literal::Pos(root)];
                    body.extend(tie);
                    compiled.push(Rule {
                        head: Atom {
                            rel: legality::DatalogLegality::WAIVED,
                            terms: vec![
                                Term::Val(Value::Sym(*E::ID)),
                                Term::Var(legality::DatalogLegality::CARD_VAR),
                                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                                Term::Val(Value::Sym(*id)),
                            ],
                        },
                        body,
                    });
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;

    use super::compile_card_waivers;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([TEST_BATTLE_FERVOR, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority();
        game.read_rules(|answers, _legal| {
            let candidate = legality::DatalogLegality::candidate_for::<events::Attack>();
            let refs = legality::DatalogLegality::event_refs::<events::Attack>();
            assert!(refs.is_some());
            let (card, holder) = refs.unwrap();
            let mut compiled = Vec::new();
            let mut next_hold: usize = 0;
            let mut inputs = Vec::new();
            compile_card_waivers::<events::Attack>(
                answers,
                *bears,
                &card,
                &holder,
                &candidate.head,
                Vec::new(),
                &mut compiled,
                &mut next_hold,
                &mut inputs,
            );
            assert_eq!(
                compiled.iter().filter(|rule| *rule.head.rel == "waived").count(),
                1,
                "the fervor's as-though waiver is the only waiver of summoning sickness here"
            );
            assert_eq!(next_hold, 0, "an unconditional waiver adds no holds rules");
        })
        .unwrap();
    }
}
