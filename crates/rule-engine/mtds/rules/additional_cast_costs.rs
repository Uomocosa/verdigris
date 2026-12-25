use bevy::prelude::Entity;

use crate::rules;

pub fn additional_cast_costs(
    answers: &rules::Rules,
    spell: Entity,
) -> Vec<vocabulary::terms::AdditionalCost> {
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
    let mut costs: Vec<vocabulary::terms::AdditionalCost> = Vec::new();
    let mut instances: std::collections::HashMap<vocabulary::terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in &keywords {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        if let Some(additional) = keyword.additional_cost_with_instance(current)
            && !costs.contains(&additional)
        {
            bevy::log::trace!(
                target: "verdigris::118.8",
                ?spell,
                keyword_id = ?additional.id,
                "additional cost from the object's layered abilities"
            );
            costs.push(additional);
        }
    }
    costs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;

    use super::additional_cast_costs;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(HAND).exactly::<1>(THINK_TWICE)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(additional_cast_costs(&answers, *think_twice), Vec::new());
            })
            .unwrap();
        Ok(())
    }
}
