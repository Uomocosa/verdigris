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
    if found.is_some_and(|found| found.contains::<cards::PhasedOut>()) {
        return false;
    }
    if found.is_some_and(|found| found.contains::<cards::OnBattlefield>())
        && let Some(subject) = viewpoint
    {
        return answers.characteristics(subject, false).subtypes.contains(subtype);
    }
    if let Some(subject) = viewpoint
        && answers.is_on_stack(subject)
    {
        return answers.characteristics(subject, false).subtypes.contains(subtype);
    }
    let marker = found.and_then(|found| found.get::<cards::EffectiveSubtypes>());
    let printed = viewpoint.and_then(|subject| answers.definitions.get(subject).ok()).is_some_and(
        |definition| {
            definition.type_line.subtypes.contains(&subtype)
                || definition.has_keyword(&magic_vocabulary::keywords::changeling())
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

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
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
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE]).mana_pool(mana![1, U]),
            P2.battlefield([FOREST]),
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.cast(ripple).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !eval_subtype(&answers, crate::cards::FOREST, Some(*forest), false),
                    "702.26b: a phased-out Forest has no visible subtype"
                );
            })
            .unwrap();
        Ok(())
    }
}
