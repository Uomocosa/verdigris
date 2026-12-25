use bevy::prelude::Entity;

use crate::rules;

pub fn alternative_cast_costs(
    answers: &rules::Rules,
    spell: Entity,
    zone: vocabulary::terms::ZoneName,
) -> Vec<vocabulary::terms::AlternativeCost> {
    let Ok(definition) = answers.definitions.get(spell) else {
        return Vec::new();
    };
    let has_effect = answers.effects.iter().any(|effect| effect.affected == spell);
    let mut keywords: Vec<vocabulary::logic::Keyword> = if has_effect {
        answers.characteristics(spell, false).keywords
    } else {
        definition.keywords().collect()
    };
    let granted = answers.granted_keywords(spell);
    if has_effect {
        let mut present = keywords.clone();
        for keyword in granted {
            match present.iter().position(|candidate| candidate == &keyword) {
                Some(position) => {
                    present.remove(position);
                }
                None => keywords.push(keyword),
            }
        }
    } else {
        keywords.extend(granted);
    }
    bevy::log::trace!(
        target: "verdigris::118.9",
        ?spell,
        ?zone,
        keyword_ids = ?keywords.iter().map(|keyword| keyword.id).collect::<Vec<_>>(),
        "alternative costs as layered"
    );
    let mut costs: Vec<vocabulary::terms::AlternativeCost> = Vec::new();
    let mut instances: std::collections::HashMap<vocabulary::terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in &keywords {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        if let Some(alternative) = keyword.alternative_cost_with_instance(current)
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
