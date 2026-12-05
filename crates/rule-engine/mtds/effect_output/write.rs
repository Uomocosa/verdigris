use bevy::prelude::Commands;

use crate::cards;
use crate::damage;
use crate::events;
use crate::rules;

pub fn write(
    output: rules::EffectOutput,
    commands: &mut Commands,
    applied: &[rules::ReplacementInstance],
) {
    match output {
        rules::EffectOutput::Event(event) => event.announce_with_applied(commands, applied),
        rules::EffectOutput::CreateTokens {
            count,
            definition,
            owner,
        } => {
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
            }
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
                write(
                    EffectOutput::Event(rules::AnyEvent::WinGame(events::WinGame { player })),
                    &mut commands,
                    &[],
                );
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
}
