use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn characteristic_amount<E: Event>(
    answers: &rules::Rules,
    amount: terms::CharacteristicOf,
    event: &E,
    source: Entity,
) -> u32 {
    let terms::CharacteristicOf {
        characteristic,
        subject,
    } = amount;
    let terms::Subject::One(reference) = subject else {
        return 0;
    };
    let entity = answers
        .resolve(reference, event)
        .or_else(|| {
            (reference == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                .then_some(ArgValue::Entity(source))
        })
        .and_then(|value| match value {
            ArgValue::Entity(entity) => Some(entity),
            ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
            ArgValue::Player(player) => Some(*player),
            ArgValue::Entities(entities) => entities.first().copied(),
            ArgValue::Amount(_) | ArgValue::Event(_) | ArgValue::Counter(_) => None,
        });
    let Some(entity) = entity else {
        return 0;
    };
    if characteristic == terms::Characteristic::ManaValue {
        return answers.characteristics(entity, true).mana_value;
    }
    if characteristic == terms::Characteristic::Loyalty {
        return answers.characteristics(entity, true).loyalty.unwrap_or(0);
    }
    answers.characteristics(entity, true).power_toughness.map_or(0, |power_toughness| {
        let found = match characteristic {
            terms::Characteristic::Power => power_toughness.power,
            terms::Characteristic::Toughness => power_toughness.toughness,
            terms::Characteristic::ManaValue | terms::Characteristic::Loyalty => 0,
        };
        u32::try_from(found).unwrap_or(0)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::THIS;
    use magic_vocabulary::card_text;

    use super::characteristic_amount;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: *bears,
                };
                assert_eq!(
                    characteristic_amount(&answers, card_text::power().of(THIS), &event, *bears),
                    2
                );
                assert_eq!(
                    characteristic_amount(
                        &answers,
                        card_text::mana_value().of(THIS),
                        &event,
                        *bears
                    ),
                    2
                );
            })
            .unwrap();
        Ok(())
    }
}
