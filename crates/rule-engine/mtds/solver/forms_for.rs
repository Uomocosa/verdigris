use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;
use crate::zones;

pub fn forms_for(answers: &rules::Rules, card: Entity) -> Vec<terms::CastForm> {
    let mut forms = vec![terms::CastForm::Normal];
    let Ok(definition) = answers.definitions.get(card) else {
        return forms;
    };
    if definition.is_split() {
        let mut forms = vec![
            terms::CastForm::SplitHalf(terms::Face::Front),
            terms::CastForm::SplitHalf(terms::Face::Back),
        ];
        let origin = answers
            .entities
            .get(card)
            .ok()
            .and_then(|found| found.get::<zones::InZone>())
            .and_then(|in_zone| answers.zones.get(**in_zone).ok())
            .map(|(_, name, _)| *name);
        if definition.has_fuse() && origin == Some(terms::ZoneName::Hand) {
            forms.push(terms::CastForm::Fused);
        }
        return forms;
    }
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
    for alternative in answers.alternative_cast_costs(card, origin) {
        let form =
            terms::CastForm::for_alternative_cost(definition, alternative.id, alternative.instance);
        if !forms.contains(&form) {
            forms.push(form);
        }
    }
    for ability in definition.face_down_abilities() {
        let form = terms::CastForm::FaceDown(ability.id);
        if !forms.contains(&form) {
            forms.push(form);
        }
    }
    forms
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use crate::testing::ZOETIC_CAVERN;
    use magic_vocabulary::terms;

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
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                ]
            );
        })
        .unwrap();
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([ZOETIC_CAVERN]), P2]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                forms_for(&answers.rules, *cavern),
                vec![
                    terms::CastForm::Normal,
                    terms::CastForm::FaceDown(terms::KeywordId("702.37a/morph")),
                ],
                "702.37a: morph is listed next to the printed form"
            );
        })
        .unwrap();
        Ok(())
    }
}
