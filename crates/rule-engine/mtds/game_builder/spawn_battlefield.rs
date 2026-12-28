use bevy::prelude::{App, Entity};

use crate::cards;
use crate::damage;
use crate::players;
use crate::testing;
use crate::zones;

pub fn spawn_battlefield(
    app: &mut App,
    player: players::PlayerId,
    setup: &testing::PlayerSetup,
    battlefield: Entity,
    entities: &[players::PlayerId],
) {
    for definition in setup.battlefield.iter().flatten().cloned() {
        let is_token = definition.name.is_empty() || definition.name.ends_with(" Token");
        let mut spawned = app.world_mut().spawn((
            definition,
            zones::InZone(battlefield),
            cards::Owner(player),
            cards::Controller(player),
            cards::EnteredUnder(player),
            damage::Damage(0),
        ));
        if is_token {
            spawned.insert(cards::Token);
        }
    }
    for (owner_seat, definition) in setup.battlefield_owned_by.iter().cloned() {
        let owner = entities.get(owner_seat.saturating_sub(1)).copied().unwrap_or(player);
        let is_token = definition.name.is_empty() || definition.name.ends_with(" Token");
        let mut spawned = app.world_mut().spawn((
            definition,
            zones::InZone(battlefield),
            cards::Owner(owner),
            cards::Controller(player),
            cards::EnteredUnder(player),
            damage::Damage(0),
        ));
        if is_token {
            spawned.insert(cards::Token);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::cards;
    use crate::damage;
    use crate::players;
    use crate::testing::*;

    use super::spawn_battlefield;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let other = players::PlayerId(app.world_mut().spawn_empty().id());
        let battlefield = app.world_mut().spawn_empty().id();
        let setup = P1
            .battlefield([GRIZZLY_BEARS, SOLDIER_TOKEN])
            .battlefield_owned_by(&P2, [SOLDIER_TOKEN]);
        spawn_battlefield(&mut app, player, &setup, battlefield, &[player, other]);
        let mut query = app.world_mut().query::<(Option<&cards::Token>, &damage::Damage)>();
        let rows: Vec<bool> =
            query.iter(app.world()).map(|(token, _damage)| token.is_some()).collect();
        assert_eq!(rows.len(), 3, "both battlefield lists spawned");
        assert_eq!(
            rows.iter().filter(|is_token| **is_token).count(),
            2,
            "the Grizzly Bears is no token; both Soldier Tokens are tokens"
        );
    }
}
