use bevy::prelude::App;

use crate::REVEALED_COMPANION;
use crate::cards;
use crate::players;
use crate::testing;

pub fn spawn_companion(app: &mut App, player: players::PlayerId, setup: &testing::PlayerSetup) {
    if let Some(definition) = setup.companion.clone() {
        let mut designations = cards::Designations::default();
        match definition.companion_condition() {
            Some(condition)
                if testing::GameBuilder::starting_deck_fulfils(
                    &condition,
                    &testing::GameBuilder::starting_deck(setup),
                ) =>
            {
                designations.insert(REVEALED_COMPANION);
            }
            Some(_) => {
                bevy::log::trace!(target: "verdigris::103.2b", ?player, card = ?definition.name, "702.139a/103.2b: the starting deck does not fulfil the printed companion condition, so the card is not revealed");
            }
            None => {
                bevy::log::trace!(target: "verdigris::103.2b", ?player, card = ?definition.name, "no companion reveal written on the card; placed outside the game without the revealed-companion designation");
            }
        }
        let _ = app.world_mut().spawn((definition, cards::Owner(player), designations));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Entity, With};

    use crate::REVEALED_COMPANION;
    use crate::cards;
    use crate::players;
    use crate::testing::*;

    use super::spawn_companion;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let setup = P1.companion(KAHEERA_THE_ORPHANGUARD).empty_library();

        spawn_companion(&mut app, player, &setup);

        let mut found = app
            .world_mut()
            .query_filtered::<(Entity, &cards::Designations), With<cards::CardDefinition>>();
        let found: Vec<Entity> = found
            .iter(app.world())
            .filter_map(|(entity, held)| held.contains(REVEALED_COMPANION).then_some(entity))
            .collect();
        assert_eq!(found.len(), 1);
    }
}
