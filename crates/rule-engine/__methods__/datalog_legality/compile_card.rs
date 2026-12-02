use bevy::prelude::Entity;
use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn compile_card<E: Event>(
    answers: &rules::Rules,
    source: Entity,
) -> Result<legality::CompiledCardRules, legality::TranslationError> {
    let empty = || legality::CompiledCardRules {
        event: *E::ID,
        rules: Vec::new(),
        holds_used: 0,
        inputs: Vec::new(),
    };
    let Some((card, holder)) = legality::DatalogLegality::event_refs::<E>() else {
        return Ok(empty());
    };
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let mut compiled_rules = Vec::new();
    let mut next_hold: usize = 0;
    let mut inputs = Vec::new();
    let mut restriction_ids = Vec::new();
    legality::DatalogLegality::compile_card_restrictions::<E>(
        answers,
        source,
        &card,
        &holder,
        &candidate.head,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
        &mut restriction_ids,
    )?;
    legality::DatalogLegality::compile_card_waivers::<E>(
        answers,
        source,
        &card,
        &holder,
        &candidate.head,
        restriction_ids,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
    )?;
    Ok(legality::CompiledCardRules {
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
    use vocabulary::rules::traits::event::Event;

    use super::compile_card;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let blocking = compile_card::<events::DeclareBlocker>(answers, *drake).unwrap();
            assert_eq!(blocking.event, *events::DeclareBlocker::ID);
            assert!(
                blocking.rules.iter().any(|rule| *rule.head.rel == "violates"),
                "the drake's flying is the only card restriction on this pair"
            );
            assert!(blocking.holds_used > 0);
            let play = compile_card::<events::Play>(answers, *drake).unwrap();
            assert_eq!(play.rules, Vec::<frogmyr::Rule>::new());
            assert_eq!(play.holds_used, 0);
        })
        .unwrap();
        for card in ALL_CARDS {
            let (mut game, _) = MockGame::new([P1.battlefield([*card]), P2]);
            game.pass_priority()?;
            game.read_rules(|answers, _legal| {
                let sources: Vec<_> = answers.entities.iter().map(|entity| entity.id()).collect();
                for source in sources {
                    compile_card::<events::Play>(answers, source)
                        .unwrap_or_else(|error| panic!("card {} Play: {error:?}", card.name));
                    compile_card::<events::Cast>(answers, source)
                        .unwrap_or_else(|error| panic!("card {} Cast: {error:?}", card.name));
                    compile_card::<events::Attack>(answers, source)
                        .unwrap_or_else(|error| panic!("card {} Attack: {error:?}", card.name));
                    compile_card::<events::DeclareBlocker>(answers, source).unwrap_or_else(
                        |error| panic!("card {} DeclareBlocker: {error:?}", card.name),
                    );
                }
            })
            .unwrap();
        }
        Ok(())
    }
}
