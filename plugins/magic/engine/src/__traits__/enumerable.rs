use bevy::prelude::Entity;

use magic_vocabulary::logic::{Filter, Players};

use crate::each::Each;
use crate::game::Game;
use crate::object::Object;
use crate::player::Player;

pub trait Enumerable {
    type Item;

    fn each(self, game: &Game) -> Each<Self::Item>;
}

impl Enumerable for Players {
    type Item = Player;

    fn each(self, game: &Game) -> Each<Player> {
        match game.read_players() {
            Ok(snapshots) => Each::new(
                snapshots
                    .iter()
                    .map(|snapshot| {
                        Player::new(
                            magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(
                                snapshot.handle,
                            ))),
                            snapshot.life,
                            snapshot.counters.clone(),
                        )
                    })
                    .collect(),
            ),
            Err(_error) => Each::failed(),
        }
    }
}

impl Enumerable for Filter {
    type Item = Object;

    fn each(self, game: &Game) -> Each<Object> {
        match game.read_all(self) {
            Ok(snapshots) => Each::new(snapshots.iter().map(Object::new).collect()),
            Err(_error) => Each::failed(),
        }
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::PLAYER;
    use magic_vocabulary::prelude::creature;

    use crate::{FixedReads, Game, ObjectSnapshot, PlayerSnapshot};

    use super::Enumerable;

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            players: vec![PlayerSnapshot {
                handle: 1,
                life: 0,
                counters: Vec::new(),
            }],
            objects: vec![ObjectSnapshot {
                handle: 10,
                names: Vec::new(),
                controller: 1,
                toughness: Some(0),
                loyalty: None,
                world_since: None,
                tapped: false,
            }],
            ..FixedReads::default()
        };
        let game = Game::default().borrowed(&reads);
        assert_eq!(PLAYER.each(&game).items.len(), 1);
        let creatures = creature().each(&game);
        assert_eq!(
            creatures.items.first().map(crate::Object::toughness),
            Some(0)
        );
    }
}
