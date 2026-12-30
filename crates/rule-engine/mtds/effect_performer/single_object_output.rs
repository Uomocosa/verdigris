use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn single_object_output<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    cause: rules::EventId,
) -> Option<rules::EffectOutput> {
    let event = match kind {
        terms::EffectKind::RegenerationApplied => {
            rules::AnyEvent::RegenerationApplied(events::RegenerationApplied {
                permanent: permanent_target?,
                cause,
            })
        }
        terms::EffectKind::RemoveAllDamage => rules::AnyEvent::RemoveDamage(events::RemoveDamage {
            permanent: permanent_target?,
            cause,
        }),
        terms::EffectKind::BeginTheGameOnTheBattlefield => {
            rules::AnyEvent::BeginTheGameOnTheBattlefield(events::BeginTheGameOnTheBattlefield {
                card: permanent_target.or(Some(context.source))?,
            })
        }
        _ => return None,
    };
    Some(rules::EffectOutput::Event(event))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::single_object_output;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let permanent = Entity::from_raw_u32(1).unwrap();
        let output = game
            .app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                single_object_output(
                    &rules::EffectPerformer,
                    &terms::EffectKind::RegenerationApplied,
                    &context,
                    Some(permanent),
                    rules::EventId("608.2/resolve"),
                )
            })
            .unwrap();
        assert!(
            matches!(
                &output,
                Some(rules::EffectOutput::Event(rules::AnyEvent::RegenerationApplied(
                    events::RegenerationApplied { permanent: found, cause }
                ))) if *found == permanent
                    && *cause == rules::EventId("608.2/resolve")
            ),
            "the output is the regeneration event for the named permanent"
        );
    }
}
