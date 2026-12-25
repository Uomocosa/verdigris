use bevy::prelude::Entity;

use crate::cards;
use crate::rules;

pub fn alternative_cast_costs(
    answers: &rules::Rules,
    spell: Entity,
    zone: vocabulary::terms::ZoneName,
) -> Vec<vocabulary::terms::AlternativeCost> {
    let Ok(definition) = answers.definitions.get(spell) else {
        return Vec::new();
    };
    let mut costs = definition.alternative_cast_costs_from(zone);
    let has_effect = answers.effects.iter().any(|effect| effect.affected == spell);
    let characteristics = if has_effect {
        answers.characteristics(spell, false)
    } else {
        cards::Characteristics::from_printed(definition, true)
    };
    bevy::log::trace!(
        target: "verdigris::118.9",
        ?spell,
        ?zone,
        keyword_ids = ?characteristics.keywords.iter().map(|keyword| keyword.id).collect::<Vec<_>>(),
        printed_costs = ?costs.iter().map(|cost| cost.id).collect::<Vec<_>>(),
        "alternative costs as layered"
    );
    for keyword in characteristics.keywords.iter().chain(answers.granted_keywords(spell).iter()) {
        if let Some(alternative) = keyword.alternative_cost()
            && alternative.from == zone
            && !costs.contains(&alternative)
        {
            bevy::log::trace!(
                target: "verdigris::118.9",
                ?spell,
                keyword_id = ?alternative.id,
                "alternative cost from the object's layered abilities"
            );
            costs.push(alternative);
        }
    }
    costs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::rules;
    use crate::testing::LATCHKEY_FAERIE;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::alternative_cast_costs;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([LATCHKEY_FAERIE]), P2]);
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let costs =
                    alternative_cast_costs(&answers, *faerie, vocabulary::terms::ZoneName::Hand);
                assert!(
                    costs
                        .iter()
                        .any(|cost| cost.id == vocabulary::terms::KeywordId("702.76a/prowl")),
                    "prowl is read from the spell's abilities: {costs:?}"
                );
            })
            .unwrap();
        Ok(())
    }
}
