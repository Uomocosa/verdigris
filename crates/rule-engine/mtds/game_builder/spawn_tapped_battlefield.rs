use bevy::prelude::{App, Entity};

use crate::cards;
use crate::counters;
use crate::damage;
use crate::players;
use crate::testing;
use crate::zones;

pub fn spawn_tapped_battlefield(
    app: &mut App,
    player: players::PlayerId,
    setup: &testing::PlayerSetup,
    battlefield: Entity,
) {
    for definition in setup.tapped_battlefield.iter().cloned() {
        let is_token = definition.name.is_empty() || definition.name.ends_with(" Token");
        let loyalty = definition.loyalty;
        let mut spawned = app.world_mut().spawn((
            definition,
            zones::InZone(battlefield),
            cards::Owner(player),
            cards::Controller(player),
            cards::EnteredUnder(player),
            damage::Damage(0),
            cards::Tapped,
        ));
        if let Some(loyalty) = loyalty {
            let mut held = counters::Counters::default();
            held.add(magic_vocabulary::LOYALTY, loyalty);
            spawned.insert(held);
        }
        if is_token {
            spawned.insert(cards::Token);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::cards;
    use crate::players;
    use crate::testing::*;

    use super::spawn_tapped_battlefield;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let battlefield = app.world_mut().spawn_empty().id();
        let setup = P1.battlefield_tapped([GRIZZLY_BEARS, SOLDIER_TOKEN]);
        spawn_tapped_battlefield(&mut app, player, &setup, battlefield);
        let mut query = app.world_mut().query::<(Option<&cards::Token>, &cards::Tapped)>();
        let rows: Vec<bool> =
            query.iter(app.world()).map(|(token, _tapped)| token.is_some()).collect();
        assert_eq!(rows.len(), 2, "both tapped permanents spawned");
        assert_eq!(
            rows.iter().filter(|is_token| **is_token).count(),
            1,
            "the tapped Grizzly Bears is no token; the tapped Soldier Token is one"
        );
    }
}
