use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_shuffle_effects<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    object: Option<Entity>,
    kind: &terms::EffectKind,
) -> Vec<rules::EffectOutput> {
    let cause = context.cause;
    let (terms::EffectKind::Shuffle { zone } | terms::EffectKind::ShuffleObjects { zone }) = kind
    else {
        return Vec::new();
    };
    if matches!(kind, terms::EffectKind::ShuffleObjects { .. }) {
        let Some(object) = object else {
            return Vec::new();
        };
        let mut owner_found = object;
        while let Some(next) = context
            .answers
            .entities
            .get(owner_found)
            .ok()
            .and_then(|entity| entity.get::<zones::LeftZone>())
            .map(|left| **left)
        {
            owner_found = next;
        }
        let Some(owner) = context
            .answers
            .entities
            .get(owner_found)
            .ok()
            .and_then(|entity| entity.get::<cards::Owner>())
            .copied()
        else {
            return Vec::new();
        };
        let mut each = context.clone();
        each.chosen_target = None;
        let mut outputs = Vec::new();
        outputs.extend(performer.move_to_zone(
            &each,
            Some(object),
            zone,
            &[],
            None,
            false,
            None,
            cause,
            None,
        ));
        bevy::log::trace!(
            target: "verdigris::701.24c",
            object = ?object,
            zone = ?zone,
            owner = ?*owner,
            "701.24c: shuffle the objects into their owner's library, then shuffle that library"
        );
        outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Shuffle(
            events::Shuffle {
                player: *owner,
                cause,
                source: context.source,
                zone: *zone,
            },
        )));
        return outputs;
    }
    let controller_only = [context.controller];
    let affected = if affected.is_empty() {
        &controller_only[..]
    } else {
        affected
    };
    affected
        .iter()
        .map(|player| {
            rules::EffectOutput::Event(rules::AnyEvent::Shuffle(events::Shuffle {
                player: *player,
                cause,
                source: context.source,
                zone: *zone,
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::LIBRARY;
    use crate::YOU;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::perform_shuffle_effects;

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
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let kind = terms::EffectKind::Shuffle {
                    zone: LIBRARY.of(YOU).into(),
                };
                let outputs = perform_shuffle_effects(
                    &rules::EffectPerformer,
                    &context,
                    &[player],
                    None,
                    &kind,
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Shuffle(shuffled)) = &outputs[0]
                else {
                    panic!("expected one shuffle output");
                };
                assert_eq!(shuffled.player, player);
                let bare =
                    perform_shuffle_effects(&rules::EffectPerformer, &context, &[], None, &kind);
                assert_eq!(bare.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Shuffle(shuffled)) = &bare[0]
                else {
                    panic!("expected one shuffle output");
                };
                assert_eq!(shuffled.player, context.controller);
            })
            .unwrap();
    }
}
