use bevy::prelude::Entity;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::actions;
use crate::legality;
use crate::rules;

pub fn pick_check_rules<E: Event>(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
    build: impl Fn(Entity) -> E,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    program_rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<(), legality::TranslationError> {
    let candidate = legality::DatalogLegality::candidate_for::<E>().head;
    let mut listed: Vec<Entity> = answers.visible_entities(pick.player);
    listed.extend(answers.players_in_game(rules::Players::All, None).iter().map(|player| **player));
    listed.sort();
    listed.dedup();
    let mut written: Vec<rules::RestrictionId> = Vec::new();
    for target in &listed {
        let event = build(*target);
        let changes =
            legality::DatalogLegality::holder_changes(answers, &event, rules::Target::event::<E>());
        for change in &changes {
            let rules::Change::Restrict { restriction, .. } = change else {
                continue;
            };
            legality::DatalogLegality::waiver_rules(
                answers,
                &event,
                restriction.id,
                &candidate,
                card,
                holder,
                *E::ID,
                program_rules,
                next_hold,
            )?;
        }
        if changes.iter().all(|change| match change {
            rules::Change::Restrict { restriction, .. } => written.contains(&restriction.id),
            _ => true,
        }) {
            continue;
        }
        legality::DatalogLegality::card_restriction_rules(
            answers,
            &event,
            &candidate,
            card,
            holder,
            *E::ID,
            program_rules,
            next_hold,
        )?;
        for change in &changes {
            let rules::Change::Restrict { restriction, .. } = change else {
                continue;
            };
            if written.contains(&restriction.id) {
                continue;
            }
            if !program_rules.iter().any(|rule| {
                *rule.head.rel == *legality::DatalogLegality::VIOLATES
                    && rule.head.terms.first() == Some(&Term::Val(Value::Sym(*E::ID)))
                    && rule.head.terms.last() == Some(&Term::Val(Value::Sym(restriction.id.card)))
            }) {
                if legality::DatalogLegality::translatable_restriction(
                    &event,
                    restriction,
                    card,
                    holder,
                    &candidate,
                ) {
                    return Err(legality::TranslationError::TooManyConditions(
                        legality::DatalogLegality::HOLDS_NAMES.len(),
                    ));
                }
                return Err(legality::TranslationError::Untranslatable(
                    restriction.condition.clone(),
                ));
            }
            written.push(restriction.id);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::effects;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::rules::traits::event::Event;

    use super::pick_check_rules;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let matching = actions::PickChoice {
            id: actions::ChoiceId("701.9b/discard"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::Discard {
                    cause: events::Discard::ID,
                },
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.read_rules(|answers, _| {
            let mut program_rules = legality::Ruleset::base_rules::<events::Discard>();
            let mut next_hold = 0;
            pick_check_rules(
                answers,
                &matching,
                |target| events::Discard {
                    cards: vec![target],
                    cause: events::Discard::ID,
                },
                &rules::ArgRef::Arg(events::Discard::CARDS),
                &rules::ArgRef::Arg(events::Discard::CAUSE),
                &mut program_rules,
                &mut next_hold,
            )
            .unwrap();
            assert!(
                program_rules.iter().any(|rule| *rule.head.rel == "candidate"),
                "the Discard base rules cover the player source"
            );
            assert!(
                !program_rules.iter().any(|rule| *rule.head.rel == "pick_match"),
                "this helper compiles only the check rules, not the filter"
            );
        })
        .unwrap();
        Ok(())
    }
}
