use bevy::prelude::Entity;
use frogmyr::Rule;

use crate::actions;
use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::rules;

pub fn pick_check_rules<E: DatalogEvent>(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
    build: impl Fn(Entity) -> E,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    program_rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<(), datalog::TranslationError> {
    let Some(candidate) =
        datalog::Solver::candidate_for::<E>().into_iter().next().map(|rule| rule.head)
    else {
        return Ok(());
    };
    let mut listed: Vec<Entity> = answers.visible_entities(pick.player);
    listed.extend(answers.players_in_game(rules::Players::All, None).iter().map(|player| **player));
    listed.sort();
    listed.dedup();
    let mut written: Vec<rules::RestrictionId> = Vec::new();
    let modifications = rules::ModificationsCache::new(answers);
    for target in &listed {
        let event = build(*target);
        let changes = datalog::Solver::holder_changes(
            answers,
            &modifications,
            &event,
            rules::Target::event::<E>(),
        );
        for change in &changes {
            let rules::Change::Restrict { restriction, .. } = change else {
                continue;
            };
            datalog::Solver::waiver_rules(
                &modifications,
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
        datalog::Solver::card_restriction_rules(
            answers,
            &modifications,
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
            written.push(restriction.id);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::effects;
    use crate::events;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event;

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
                    spell: *bears,
                },
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.read_rules(|answers, _| {
            let mut program_rules = datalog::Ruleset::base_rules::<events::Discard>();
            let mut next_hold = 0;
            pick_check_rules(
                &answers.rules,
                &matching,
                |target| events::Discard {
                    cards: vec![target],
                    cause: events::Discard::ID,
                },
                &events::Discard::X.arg,
                &events::Discard::Y.arg,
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
