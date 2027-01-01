use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

pub fn eval_characteristic<E: EventArgs>(
    answers: &rules::Rules,
    characteristic: rules::Characteristic,
    comparison: rules::Comparison,
    event: &E,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let characteristic_value = |characteristic, entity| {
        if characteristic == rules::Characteristic::Loyalty {
            return answers
                .characteristics(entity, look_back)
                .loyalty
                .map(|loyalty| i32::try_from(loyalty).unwrap_or(i32::MAX));
        }
        if characteristic == rules::Characteristic::ManaValue {
            return answers.definitions.get(entity).ok().map(|_| {
                i32::try_from(answers.characteristics(entity, look_back).mana_value)
                    .unwrap_or(i32::MAX)
            });
        }
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| {
                let last_known = look_back
                    .then(|| {
                        found.get::<zones::LastKnown>().and_then(|known| known.power_toughness)
                    })
                    .flatten();
                let live = found.get::<cards::EffectivePT>().map(|effective| **effective);
                bevy::log::trace!(
                    target: "verdigris::613.1",
                    ?entity,
                    ?characteristic,
                    look_back,
                    ?last_known,
                    ?live,
                    "characteristic answer read"
                );
                if let Some(last_known) = last_known {
                    return Some(last_known);
                }
                if answers.is_on_stack(entity) {
                    return answers.characteristics(entity, look_back).power_toughness;
                }
                live
            })
            .and_then(|effective| match characteristic {
                rules::Characteristic::Power => Some(effective.power),
                rules::Characteristic::Toughness => Some(effective.toughness),
                rules::Characteristic::ManaValue | rules::Characteristic::Loyalty => None,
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
                Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                Some(ArgValue::Player(player)) => Some(*player),
                Some(ArgValue::Entities(entities)) => entities.first().copied(),
                Some(ArgValue::Amount(_) | ArgValue::Event(_) | ArgValue::Counter(_)) | None => {
                    None
                }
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
                    false,
                ));
                assert!(!eval_characteristic(
                    &answers,
                    rules::Characteristic::Power,
                    rules::Comparison::OrMore(3),
                    &event,
                    Some(*bears),
                    false,
                ));
                assert!(eval_characteristic(
                    &answers,
                    rules::Characteristic::ManaValue,
                    rules::Comparison::OrMore(2),
                    &event,
                    Some(*bears),
                    false,
                ));
                assert!(!eval_characteristic(
                    &answers,
                    rules::Characteristic::ManaValue,
                    rules::Comparison::OrMore(3),
                    &event,
                    Some(*bears),
                    false,
                ));
            })
            .unwrap();
        Ok(())
    }
}
