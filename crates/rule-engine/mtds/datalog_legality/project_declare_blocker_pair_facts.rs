use frogmyr::Facts;

use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn project_declare_blocker_pair_facts(
    answers: &rules::Rules,
    viewer: players::PlayerId,
    facts: &mut Facts,
) {
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
    let holders = legality::DatalogLegality::legality_change_holders(answers);
    let declare_blocker_holders = holders.for_event::<events::DeclareBlocker>();
    let mut pairs_run = 0_u64;
    let mut pairs_skipped = 0_u64;
    for blocker in &visible {
        for attacker in &visible {
            let declare = events::DeclareBlocker {
                blocker: *blocker,
                attacker: *attacker,
                player: viewer,
            };
            let consulted = legality::DatalogLegality::consulted_entities(answers, &declare);
            if consulted.iter().any(|(_, entity)| declare_blocker_holders.contains(entity)) {
                legality::DatalogLegality::pair_facts_for(
                    answers,
                    facts,
                    &declare,
                    *blocker,
                    *attacker,
                    *events::DeclareBlocker::ID,
                    &rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
                    &rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
                );
                pairs_run = pairs_run.saturating_add(1);
            } else {
                pairs_skipped = pairs_skipped.saturating_add(1);
            }
        }
    }
    bevy::log::debug!(
        target: "verdigris::datalog::projection",
        declare_blocker_holders = declare_blocker_holders.len(),
        pairs_run,
        pairs_skipped,
        "project_declare_blocker_pair_facts"
    );
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::players;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::project_declare_blocker_pair_facts;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2]);
        game.read_rules(|answers, _legal| {
            let mut facts = frogmyr::Facts::default();
            project_declare_blocker_pair_facts(answers, players::PlayerId(*p1), &mut facts);
            let waived: Vec<&Vec<Value>> = facts.matching(
                &legality::DatalogLegality::WAIVED,
                &[
                    Term::Var("E"),
                    Term::Var("C"),
                    Term::Var("P"),
                    Term::Var("I"),
                ],
            );
            let expected: Vec<&Vec<Value>> = Vec::new();
            assert_eq!(waived, expected);
        })
        .unwrap();
    }
}
