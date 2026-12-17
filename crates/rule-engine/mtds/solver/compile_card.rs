use bevy::prelude::Entity;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::rules;

pub fn compile_card<E: DatalogEvent>(
    answers: &rules::Rules,
    source: Entity,
) -> Result<datalog::CompiledCardRules, datalog::TranslationError> {
    let (card, holder) = (E::X.arg, E::Y.arg);
    let Some(candidate) =
        datalog::Solver::candidate_for::<E>().into_iter().next().map(|rule| rule.head)
    else {
        return Ok(datalog::CompiledCardRules {
            event: *E::ID,
            rules: Vec::new(),
            holds_used: 0,
            inputs: Vec::new(),
        });
    };
    let mut compiled_rules = Vec::new();
    let mut next_hold: usize = 0;
    let mut inputs = Vec::new();
    let mut restriction_ids = Vec::new();
    datalog::Solver::compile_card_restrictions::<E>(
        answers,
        source,
        &card,
        &holder,
        &candidate,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
        &mut restriction_ids,
    )?;
    datalog::Solver::compile_card_waivers::<E>(
        answers,
        source,
        &card,
        &holder,
        &candidate,
        restriction_ids,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
    )?;
    Ok(datalog::CompiledCardRules {
        event: *E::ID,
        rules: compiled_rules,
        holds_used: next_hold,
        inputs,
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::testing::ALL_CARDS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use vocabulary::logic::event::Event;

    use super::compile_card;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let blocking = compile_card::<events::DeclareBlocker>(&answers.rules, *drake).unwrap();
            assert_eq!(blocking.event, *events::DeclareBlocker::ID);
            assert!(
                blocking.rules.iter().any(|rule| *rule.head.rel == "violates"),
                "the drake's flying is the only card restriction on this pair"
            );
            assert!(blocking.holds_used > 0);
            let play = compile_card::<events::Play>(&answers.rules, *drake).unwrap();
            assert_eq!(play.rules, Vec::<frogmyr::Rule>::new());
            assert_eq!(play.holds_used, 0);
        })
        .unwrap();
        for card in ALL_CARDS {
            let (mut game, _) = MockGame::new([P1.battlefield([*card]), P2]);
            game.pass_priority()?;
            game.read_rules(|answers, _legal| {
                let sources: Vec<_> =
                    answers.rules.entities.iter().map(|entity| entity.id()).collect();
                for source in sources {
                    compile_card::<events::Play>(&answers.rules, source)
                        .unwrap_or_else(|error| panic!("card {} Play: {error:?}", card.name));
                    compile_card::<events::Cast>(&answers.rules, source)
                        .unwrap_or_else(|error| panic!("card {} Cast: {error:?}", card.name));
                    compile_card::<events::Attack>(&answers.rules, source)
                        .unwrap_or_else(|error| panic!("card {} Attack: {error:?}", card.name));
                    compile_card::<events::DeclareBlocker>(&answers.rules, source).unwrap_or_else(
                        |error| panic!("card {} DeclareBlocker: {error:?}", card.name),
                    );
                }
            })
            .unwrap();
        }
        Ok(())
    }
}
