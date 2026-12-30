use bevy::prelude::Entity;

use crate::rules;

pub fn alternative_cast_costs(
    answers: &rules::Rules,
    spell: Entity,
    zone: magic_vocabulary::terms::ZoneName,
) -> Vec<magic_vocabulary::terms::ActionCost> {
    let keywords = answers.cast_keywords(spell);
    bevy::log::trace!(
        target: "verdigris::118.9",
        ?spell,
        ?zone,
        keyword_ids = ?keywords.iter().map(|keyword| keyword.id).collect::<Vec<_>>(),
        "alternative costs as layered"
    );
    let mut costs: Vec<magic_vocabulary::terms::ActionCost> = Vec::new();
    for (keyword, current) in magic_vocabulary::logic::Keyword::instances_in_order(keywords) {
        if let Some(alternative) = keyword.alternative_cost_with_instance(current)
            && alternative.from == Some(zone)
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
                let costs = alternative_cast_costs(
                    &answers,
                    *faerie,
                    magic_vocabulary::terms::ZoneName::Hand,
                );
                assert!(
                    costs
                        .iter()
                        .any(|cost| cost.id == magic_vocabulary::terms::KeywordId("702.76a/prowl")),
                    "prowl is read from the spell's abilities: {costs:?}"
                );
            })
            .unwrap();
        Ok(())
    }
}
