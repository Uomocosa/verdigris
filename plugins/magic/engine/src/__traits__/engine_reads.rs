use magic_vocabulary::logic::Filter;

use crate::basic::structs::{ObjectSnapshot, PlayerSnapshot};
use verdigris_plugin::ReadError;

pub trait EngineReads {
    fn read_players(&self) -> Result<Vec<PlayerSnapshot>, ReadError>;
    fn read_all(&self, filter: &Filter) -> Result<Vec<ObjectSnapshot>, ReadError>;
    fn read_active_player(&self) -> Result<Option<u32>, ReadError>;
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text::tapped;
    use magic_vocabulary::prelude::creature;

    use crate::basic::structs::{ObjectSnapshot, Permanent, PlayerSnapshot};
    use crate::game::Game;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![PlayerSnapshot {
                handle: 1,
                life: 0,
                counters: Vec::new(),
            }],
            active_player: Some(1),
            permanents: vec![Permanent {
                handle: 10,
                names: Vec::new(),
                controller: 1,
                owner: 1,
                face_down: false,
                types: vec![magic_vocabulary::terms::CardType::Creature],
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
        let players = game.read_players().unwrap();
        assert_eq!(players.first().map(|player| player.life), Some(0));
        assert_eq!(game.read_active_player(), Ok(Some(1)));
        let creatures: Vec<ObjectSnapshot> = game.read_all(&creature()).unwrap();
        assert_eq!(creatures.len(), 1);
        assert_eq!(
            creatures.first().map(|creature| creature.toughness),
            Some(Some(0))
        );
        let tapped = game.read_all(&tapped());
        assert!(tapped.is_err(), "the copied game cannot say what is tapped");
    }
}
