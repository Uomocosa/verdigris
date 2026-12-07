use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::actions;
use crate::events;
use crate::legality;
use crate::rules;

pub fn pick_candidate_facts(answers: &rules::Rules, facts: &mut Facts, pick: &actions::PickChoice) {
    if let actions::Candidates::Fixed(set) = &pick.among {
        for candidate in set {
            let _ = facts.add(
                Rel("pick_candidate"),
                vec![
                    Value::Sym(*pick.id),
                    Value::Entity(candidate.to_bits()),
                    Value::Entity(candidate.to_bits()),
                ],
            );
        }
        return;
    }
    let actions::Candidates::Matching { context, check, .. } = &pick.among else {
        return;
    };
    let mut listed: Vec<bevy::prelude::Entity> = answers.visible_entities(pick.player);
    listed.extend(answers.players_in_game(rules::Players::All, None).iter().map(|player| **player));
    listed.sort();
    listed.dedup();
    for candidate in &listed {
        let _ = facts.add(
            Rel("pick_candidate"),
            vec![
                Value::Sym(*pick.id),
                Value::Entity(candidate.to_bits()),
                Value::Entity(context.spell_or_ability.to_bits()),
            ],
        );
    }
    if *check != actions::CandidateCheck::BecomeTarget {
        return;
    }
    let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
    let holder = rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY);
    let candidate = legality::DatalogLegality::candidate_for::<events::BecomeTarget>().head;
    for target in &listed {
        let event = events::BecomeTarget {
            target: *target,
            spell_or_ability: context.spell_or_ability,
        };
        for restriction in legality::DatalogLegality::restrictions_for::<events::BecomeTarget>() {
            if !restriction.unwaivable
                && legality::DatalogLegality::untranslated_waiver(
                    answers,
                    &event,
                    restriction.id,
                    &card,
                    &holder,
                    &candidate,
                    None,
                )
            {
                let _ = facts.add(
                    legality::DatalogLegality::WAIVED,
                    vec![
                        Value::Sym(*events::BecomeTarget::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(context.spell_or_ability.to_bits()),
                        Value::Sym(restriction.id.card),
                    ],
                );
            }
        }
        for change in legality::DatalogLegality::holder_changes(
            answers,
            &event,
            rules::Target::event::<events::BecomeTarget>(),
        ) {
            if let rules::Change::Restrict { restriction, .. } = change
                && !restriction.unwaivable
                && legality::DatalogLegality::untranslated_waiver(
                    answers,
                    &event,
                    restriction.id,
                    &card,
                    &holder,
                    &candidate,
                    None,
                )
            {
                let _ = facts.add(
                    legality::DatalogLegality::WAIVED,
                    vec![
                        Value::Sym(*events::BecomeTarget::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(context.spell_or_ability.to_bits()),
                        Value::Sym(restriction.id.card),
                    ],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Rel;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::pick_candidate_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let pick = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut facts = Facts::default();
                pick_candidate_facts(&answers, &mut facts, &pick);
                assert!(
                    facts.contains(
                        &Rel("pick_candidate"),
                        &[
                            Value::Sym("may"),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(bears.to_bits()),
                        ]
                    ),
                    "the source bears is listed as its own candidate"
                );
                for row in facts.matching(
                    &Rel("pick_candidate"),
                    &[Term::Var("CH"), Term::Var("C"), Term::Var("S")],
                ) {
                    assert_eq!(row.first(), Some(&Value::Sym("may")));
                }
            })
            .unwrap();
        Ok(())
    }
}
