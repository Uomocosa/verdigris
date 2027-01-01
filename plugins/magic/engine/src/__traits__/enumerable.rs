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
        match game.read_all(&self) {
            Ok(snapshots) => Each::new(
                snapshots
                    .iter()
                    .map(|snapshot| {
                        Object::new(
                            Entity::from_bits(u64::from(snapshot.handle)),
                            snapshot.toughness,
                            snapshot.tapped,
                        )
                    })
                    .collect(),
            ),
            Err(_error) => Each::failed(),
        }
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::PLAYER;
    use magic_vocabulary::prelude::creature;
    use magic_vocabulary::terms::CardType;

    use crate::basic::structs::{ObjectSnapshot, Permanent, PlayerSnapshot};
    use crate::game::Game;

    use super::Enumerable;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 0,
                    counters: Vec::new(),
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 5,
                    counters: Vec::new(),
                },
            ],
            permanents: vec![Permanent {
                handle: 10,
                names: Vec::new(),
                controller: 1,
                owner: 1,
                face_down: false,
                types: vec![CardType::Creature],
                supertypes: Vec::new(),
                subtypes: Vec::new(),
                colors: Vec::new(),
                keywords: Vec::new(),
                power: Some(2),
                toughness: Some(0),
                loyalty: None,
                world_since: None,
            }],
            ..Game::default()
        };
        let players = PLAYER.each(&game);
        assert_eq!(players.items.len(), 2);
        let creatures = creature().each(&game);
        assert_eq!(creatures.items.len(), 1);
        assert_eq!(
            creatures.items.first().map(crate::Object::toughness),
            Some(0)
        );
        let _ = ObjectSnapshot {
            handle: 10,
            toughness: Some(0),
            tapped: false,
        };
    }
}
