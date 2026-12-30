use magic_vocabulary::events;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

use crate::cards;
use crate::rules;
use crate::stack;

pub fn exiled_by_pair<E: EventArgs>(answers: &rules::Rules, event: &E) -> Option<logic::ArgValue> {
    let ability = event.arg(events::AbilityContext::SPELL_OR_ABILITY)?.entity()?;
    let on_stack = answers.entities.get(ability).ok()?.get::<stack::AbilityOnStack>()?;
    let link = terms::ExileLink {
        source: on_stack.source,
        pair: on_stack.pair?,
    };
    let mut exiled: Vec<bevy::prelude::Entity> = answers
        .entities
        .iter()
        .filter(|found| found.get::<cards::ExileLink>() == Some(&link))
        .map(|found| found.id())
        .filter(|object| {
            answers
                .in_zone
                .get(*object)
                .is_ok_and(|zone| answers.zones.contains(terms::ZoneName::Exile, **zone))
        })
        .collect();
    exiled.sort();
    (!exiled.is_empty()).then_some(logic::ArgValue::Entities(exiled))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::exiled_by_pair;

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
                assert_eq!(exiled_by_pair(&answers, &event), None);
            })
            .unwrap();
        Ok(())
    }
}
