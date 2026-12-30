use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_detach_effect<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    object: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let Some(object) = object else {
        return Vec::new();
    };
    if !matches!(kind, terms::EffectKind::Detach) {
        return Vec::new();
    }
    let Ok(held) = context.answers.entities.get(object) else {
        return Vec::new();
    };
    let Some(target) = held.get::<cards::Enchanting>() else {
        return Vec::new();
    };
    vec![rules::EffectOutput::Event(rules::AnyEvent::Detach(
        events::Detach {
            object,
            target: **target,
            cause,
        },
    ))]
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::perform_detach_effect;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2,
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.activate_ability(bonesplitter.activated_ability()).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_detach_effect(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Detach,
                    &context,
                    Some(*bonesplitter),
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
        Ok(())
    }
}
