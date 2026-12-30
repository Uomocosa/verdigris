use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;

#[must_use]
pub fn spell_of<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
) -> Entity {
    context
        .event
        .arg(events::AbilityContext::SPELL_OR_ABILITY)
        .and_then(|value| value.entity())
        .unwrap_or(context.source)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::spell_of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
            context.source = Entity::from(bears);
            assert_eq!(
                spell_of(&rules::EffectPerformer, &context),
                Entity::from(bears),
                "with no spell-or-ability argument, the context's source is the spell"
            );
        });
        Ok(())
    }
}
