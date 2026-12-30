use magic_vocabulary::events;
use magic_vocabulary::logic::event::Event;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn eval_this_way<E: Event>(answers: &rules::Rules, event: &E) -> bool {
    let Some(source) =
        event.arg(events::AbilityContext::SPELL_OR_ABILITY).and_then(|value| value.entity())
    else {
        return false;
    };
    let Some(pair) = event.link_pair() else {
        return false;
    };
    let wanted = cards::ExileLink { source, pair };
    E::args().iter().any(|id| {
        let Some(object) = event.arg(*id).and_then(|value| value.entity()) else {
            return false;
        };
        let new_object = answers
            .entities
            .get(object)
            .ok()
            .and_then(|found| found.get::<zones::LeftZone>().map(|left| **left))
            .unwrap_or(object);
        answers.entities.get(new_object).ok().and_then(|found| found.get::<cards::ExileLink>())
            == Some(&wanted)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_this_way;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([JOURNEY_TO_NOWHERE]), P2]);
        let [journey] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let event = events::AbilityContext {
            spell_or_ability: *journey,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !eval_this_way(&answers, &event),
                    "no pair, so nothing was exiled this way"
                );
            })
            .unwrap();
        Ok(())
    }
}
