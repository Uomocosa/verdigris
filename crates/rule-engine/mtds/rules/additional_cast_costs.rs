use bevy::prelude::Entity;

use crate::rules;

pub fn additional_cast_costs(
    answers: &rules::Rules,
    spell: Entity,
) -> Vec<magic_vocabulary::terms::ActionCost> {
    let keywords = answers.cast_keywords(spell);
    let mut costs: Vec<magic_vocabulary::terms::ActionCost> = Vec::new();
    for (keyword, current) in magic_vocabulary::logic::Keyword::instances_in_order(keywords) {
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
