use bevy::prelude::Commands;

use crate::cards;
use crate::damage;
use crate::events;
use crate::rules;
use crate::stack;

pub fn write(
    output: rules::EffectOutput,
    commands: &mut Commands,
    applied: &[rules::ReplacementInstance],
) -> (
    Vec<bevy::prelude::Entity>,
    Option<vocabulary::logic::Effect>,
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
            then,
        } => {
            let mut created = Vec::new();
            for _ in 0..count {
                let mut token_definition = definition.definition();
                if token_definition.name.is_empty() {
                    let subtype_names: Vec<String> = token_definition
                        .type_line
                        .subtypes
                        .iter()
                        .map(|subtype| {
                            let raw: &str = subtype;
                            let raw = raw.rsplit('/').next().unwrap_or(raw);
                            let mut chars = raw.chars();
                            chars.next().map_or_else(String::new, |first| {
                                first.to_uppercase().collect::<String>() + chars.as_str()
                            })
                        })
                        .collect();
                    if !subtype_names.is_empty() {
                        token_definition.name = format!("{} Token", subtype_names.join(" ")).into();
                    }
                }
                let token = commands
                    .spawn((
                        token_definition,
                        cards::Owner(owner),
                        cards::Controller(owner),
                        damage::Damage(0),
                        cards::Token,
                    ))
                    .id();
                rules::AnyEvent::Create(events::Create { token })
                    .announce_with_applied(commands, applied);
                created.push(token);
            }
            (created, then.map(|effect| *effect))
        }
        rules::EffectOutput::CreateDelayedTrigger {
            source,
            controller,
            ability,
            created,
        } => {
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
        let definition: fn() -> vocabulary::logic::CardDefinition =
            vocabulary::testing::SOLDIER_TOKEN.definition;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let (created, then) = EffectOutput::CreateTokens {
                    count: 2,
                    definition: definition.into(),
                    owner: p1.id,
                    then: None,
                }
                .write(&mut commands, &[]);
                assert_eq!(created.len(), 2);
                assert!(then.is_none());
            })
            .unwrap();
    }
}
