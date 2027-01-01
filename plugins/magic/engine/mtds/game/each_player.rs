use crate::game::Game;
use crate::player::Player;
use magic_vocabulary::logic::Outcome;

pub fn each_player<F>(game: &Game, each: F) -> Outcome
where
    F: Fn(Player) -> Outcome,
{
    game.players.iter().filter_map(|snapshot| game.player_of(snapshot.handle)).map(each).collect()
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::Action;

    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;

    use super::each_player;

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
            ..Game::default()
        };
        let outcome = each_player(&game, |player| {
            player.lose_the_game().when(player.life() <= 0)
        });
        assert_eq!(outcome.actions.len(), 1);
        assert!(matches!(
            outcome.actions.first(),
            Some(Action::Event { .. })
        ));
    }
}
