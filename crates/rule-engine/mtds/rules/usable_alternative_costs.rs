use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn usable_alternative_costs(
    answers: &rules::Rules,
    spell: Entity,
    caster: players::PlayerId,
) -> Vec<vocabulary::terms::AlternativeCost> {
    let Ok(definition) = answers.definitions.get(spell) else {
        return Vec::new();
    };
    let Some(in_zone) =
        answers.entities.get(spell).ok().and_then(|found| found.get::<zones::InZone>())
    else {
        return Vec::new();
    };
    let Ok((_, origin, _)) = answers.zones.get(**in_zone) else {
        return Vec::new();
    };
    let event = events::Cast { spell, caster };
    definition
        .alternative_cast_costs_from(*origin)
        .into_iter()
        .filter(|alternative| {
            alternative
                .condition
                .as_ref()
                .is_none_or(|condition| answers.eval(condition, &event, Some(spell)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use bevy::ecs::system::RunSystemOnce;

    use super::usable_alternative_costs;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let usable = usable_alternative_costs(&answers, *think_twice, p1.id);
                assert_eq!(usable.len(), 1);
                assert_eq!(
                    usable[0].id,
                    vocabulary::terms::KeywordId("702.34a/flashback")
                );
            })
            .unwrap();
        Ok(())
    }
}
