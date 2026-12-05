use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use vocabulary::logic::ArgValue;
use vocabulary::logic::event_args::EventArgs;
use vocabulary::terms;

pub fn eval_characteristic<E: EventArgs>(
    answers: &rules::Rules,
    characteristic: rules::Characteristic,
    comparison: rules::Comparison,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let characteristic_value = |characteristic, entity| {
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|entity| {
                entity
                    .get::<zones::LastKnown>()
                    .and_then(|last_known| last_known.power_toughness)
                    .or_else(|| entity.get::<cards::EffectivePT>().map(|effective| **effective))
            })
            .map(|effective| match characteristic {
                rules::Characteristic::Power => effective.power,
                rules::Characteristic::Toughness => effective.toughness,
            })
    };
    let Some(value) = viewpoint.and_then(|subject| characteristic_value(characteristic, subject))
    else {
        return false;
    };
    match comparison {
        rules::Comparison::Characteristic(_, ref of) => {
            let terms::Subject::One(reference) = of.subject else {
                return false;
            };
            let other = match answers.resolve(reference, event) {
                Some(ArgValue::Entity(entity)) => Some(entity),
                Some(ArgValue::Player(player)) => Some(*player),
                Some(ArgValue::Entities(entities)) => entities.first().copied(),
                Some(ArgValue::Amount(_) | ArgValue::Event(_)) | None => None,
            };
            other
                .and_then(|entity| characteristic_value(of.characteristic, entity))
                .is_some_and(|threshold| comparison.holds_against(value, threshold))
        }
        fixed => fixed.holds(value),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_characteristic;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: *bears,
                };
                assert!(eval_characteristic(
                    &answers,
                    rules::Characteristic::Power,
                    rules::Comparison::OrMore(2),
                    &event,
                    Some(*bears),
                ));
                assert!(!eval_characteristic(
                    &answers,
                    rules::Characteristic::Power,
                    rules::Comparison::OrMore(3),
                    &event,
                    Some(*bears),
                ));
            })
            .unwrap();
        Ok(())
    }
}
