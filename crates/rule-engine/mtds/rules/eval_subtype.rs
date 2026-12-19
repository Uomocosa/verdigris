use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn eval_subtype(
    answers: &rules::Rules,
    subtype: cards::SubtypeId,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let found = viewpoint.and_then(|subject| answers.entities.get(subject).ok());
    if look_back && let Some(last_known) = found.and_then(|found| found.get::<zones::LastKnown>()) {
        let result = last_known.characteristics.subtypes.contains(subtype);
        bevy::log::trace!(
            target: "verdigris::603.10a",
            ?subtype,
            ?viewpoint,
            result,
            "eval subtype from last known (603.10a)"
        );
        return result;
    }
    let marker = found.and_then(|found| found.get::<cards::EffectiveSubtypes>());
    let printed = viewpoint.and_then(|subject| answers.definitions.get(subject).ok()).is_some_and(
        |definition| {
            definition.type_line.subtypes.contains(&subtype)
                || definition.has_keyword(&vocabulary::keywords::changeling())
        },
    );
    let result = marker.as_ref().map_or(printed, |effective| effective.contains(subtype));
    bevy::log::trace!(
        target: "verdigris::subtype",
        ?subtype,
        ?viewpoint,
        has_entity = found.is_some(),
        ?marker,
        result,
        "eval subtype"
    );
    result
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_subtype;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST, GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_subtype(&answers, cards::FOREST, Some(*forest), false));
                assert!(!eval_subtype(&answers, cards::FOREST, Some(*bears), false));
                assert!(!eval_subtype(&answers, cards::FOREST, None, false));
            })
            .unwrap();
        Ok(())
    }
}
