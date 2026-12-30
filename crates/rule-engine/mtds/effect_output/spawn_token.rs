use bevy::prelude::{Commands, Entity};

use crate::cards;
use crate::damage;
use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;

pub fn spawn_token(
    commands: &mut Commands,
    mut token_definition: logic::CardDefinition,
    owner: players::PlayerId,
    applied: &[rules::ReplacementInstance],
    is_copy: bool,
    enters_tapped: bool,
) -> Entity {
    if !is_copy && token_definition.name.is_empty() {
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
    if enters_tapped {
        commands.entity(token).insert(cards::EnteringTapped);
    }
    rules::AnyEvent::Create(events::Create { token }).announce_with_applied(commands, applied);
    token
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, Entity};

    use crate::testing::*;

    use super::spawn_token;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let definition = (magic_vocabulary::testing::SOLDIER_TOKEN.definition)();
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let token =
                    spawn_token(&mut commands, definition.clone(), p1.id, &[], false, false);
                assert_ne!(token, Entity::PLACEHOLDER);
            })
            .unwrap();
    }
}
