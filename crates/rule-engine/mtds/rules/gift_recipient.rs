use bevy::prelude::Entity;
use magic_vocabulary::events;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event_args::EventArgs;

use crate::rules;
use crate::stack;

pub fn gift_recipient<E: EventArgs>(answers: &rules::Rules, event: &E) -> Option<logic::ArgValue> {
    let spell_or_ability = event.arg(events::AbilityContext::SPELL_OR_ABILITY)?.entity()?;
    let recipients: Vec<Entity> = std::iter::once(spell_or_ability)
        .chain(
            answers
                .entities
                .get(spell_or_ability)
                .ok()
                .and_then(|found| found.get::<stack::AbilityOnStack>())
                .map(|ability| ability.source),
        )
        .collect();
    recipients.iter().find_map(|entity| {
        answers
            .entities
            .get(*entity)
            .ok()
            .and_then(|found| found.get::<stack::GiftPromisedTo>())
            .map(|promised| logic::ArgValue::Player(**promised))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::gift_recipient;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([INTO_THE_FLOOD_MAW]), P2]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = events::AbilityContext {
                    spell_or_ability: *maw,
                };
                assert_eq!(gift_recipient(&answers, &context), None);
            })
            .unwrap();
        Ok(())
    }
}
