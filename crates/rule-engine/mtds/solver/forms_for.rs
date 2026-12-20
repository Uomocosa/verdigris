use bevy::prelude::Entity;
use vocabulary::terms;

use crate::rules;
use crate::zones;

pub fn forms_for(answers: &rules::Rules, card: Entity) -> Vec<terms::CastForm> {
    let mut forms = vec![terms::CastForm::Normal];
    let Ok(definition) = answers.definitions.get(card) else {
        return forms;
    };
    let Some(origin) = answers
        .entities
        .get(card)
        .ok()
        .and_then(|found| found.get::<zones::InZone>())
        .and_then(|in_zone| answers.zones.get(**in_zone).ok())
        .map(|(_, name, _)| *name)
    else {
        return forms;
    };
    for alternative in definition.alternative_cast_costs_from(origin) {
        let form = terms::CastForm::Alternative(alternative.id);
        if !forms.contains(&form) {
            forms.push(form);
        }
    }
    forms
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use vocabulary::terms;

    use super::forms_for;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                forms_for(&answers.rules, *think_twice),
                vec![
                    terms::CastForm::Normal,
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback")),
                ]
            );
        })
        .unwrap();
        Ok(())
    }
}
