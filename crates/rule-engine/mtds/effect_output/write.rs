use bevy::prelude::Commands;

use crate::cards;
use crate::rules;
use crate::stack;
use crate::zones;

pub fn write(
    output: rules::EffectOutput,
    commands: &mut Commands,
    applied: &[rules::ReplacementInstance],
) -> (
    Vec<bevy::prelude::Entity>,
    Option<magic_vocabulary::logic::Effect>,
) {
    match output {
        rules::EffectOutput::Event(event) => {
            event.announce_with_applied(commands, applied);
            (Vec::new(), None)
        }
        rules::EffectOutput::CreateTokens {
            count,
            definition,
            owner,
            enters_tapped,
            attacking,
            then,
        } => {
            let mut created = Vec::new();
            for _ in 0..count {
                created.push(rules::EffectOutput::spawn_token(
                    commands,
                    definition.definition().clone(),
                    owner,
                    applied,
                    false,
                    enters_tapped,
                ));
            }
            rules::EffectOutput::mark_attacking(commands, &created, attacking);
            (created, then.map(|effect| *effect))
        }
        rules::EffectOutput::CreateCopyTokens {
            count,
            definition,
            owner,
            enters_tapped,
            attacking,
            then,
        } => {
            let mut created = Vec::new();
            for _ in 0..count {
                created.push(rules::EffectOutput::spawn_token(
                    commands,
                    definition.clone(),
                    owner,
                    applied,
                    true,
                    enters_tapped,
                ));
            }
            rules::EffectOutput::mark_attacking(commands, &created, attacking);
            (created, then.map(|effect| *effect))
        }
        rules::EffectOutput::CreateCardCopy {
            definition,
            owner,
            zone,
            then,
        } => {
            let copy = commands
                .spawn((
                    definition,
                    cards::Owner(owner),
                    zones::InZone(zone),
                    stack::CardCopy,
                ))
                .id();
            bevy::log::trace!(
                target: "verdigris::707.12",
                ?copy,
                player = ?owner,
                zone = ?zone,
                "707.12: a copy of a card is created in the same zone as the object"
            );
            (vec![copy], then.map(|effect| *effect))
        }
        rules::EffectOutput::CreateDelayedTrigger {
            source,
            controller,
            ability,
            created,
        } => {
            bevy::log::trace!(target: "verdigris::603.7", source = ?source, controller = ?controller, objects = ?created, effect = ?ability.effect.kind, "creating delayed trigger");
            commands.spawn(stack::DelayedTrigger {
                source,
                controller,
                ability: *ability,
                objects: created,
            });
            (Vec::new(), None)
        }
        rules::EffectOutput::BecomeAttacking { tokens, player } => {
            for token in tokens {
                commands.entity(token).insert(cards::Attacking(player));
            }
            (Vec::new(), None)
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, MessageReader};

    use crate::Attempt;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectOutput;
    use crate::testing::*;

    use super::write;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let (created, then) = write(
                    EffectOutput::Event(rules::AnyEvent::WinGame(events::WinGame { player })),
                    &mut commands,
                    &[],
                );
                assert_eq!(created, Vec::<bevy::prelude::Entity>::new());
                assert!(then.is_none());
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut attempts: MessageReader<Attempt<events::WinGame>>| {
                    assert!(attempts.read().any(|attempt| **attempt == events::WinGame { player }));
                },
            )
            .unwrap();
    }

    #[test]
    fn create_tokens_returns_the_spawned_entities() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let definition: fn() -> magic_vocabulary::logic::CardDefinition =
            magic_vocabulary::testing::SOLDIER_TOKEN.definition;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let (created, then) = EffectOutput::CreateTokens {
                    count: 2,
                    definition: definition.into(),
                    owner: p1.id,
                    enters_tapped: false,
                    attacking: None,
                    then: None,
                }
                .write(&mut commands, &[]);
                assert_eq!(created.len(), 2);
                assert!(then.is_none());
            })
            .unwrap();
    }
}
