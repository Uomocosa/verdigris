use crate::logic;
use crate::terms;

/// A player to ask: `attacking_player.choose(1, OPPONENT)` (507.1).
///
/// The chooser may be absent (800.4j: the active player left and there is none);
/// the question then has nobody to ask and `Game::ask` asks nothing.
pub trait Choose {
    fn choose(self, count: u32, pool: logic::Players) -> logic::PlayerQuestion;
}

impl Choose for terms::PlayerId {
    fn choose(self, count: u32, pool: logic::Players) -> logic::PlayerQuestion {
        logic::PlayerQuestion {
            id: None,
            chooser: Some(self),
            count,
            pool,
        }
    }
}

impl Choose for Option<terms::PlayerId> {
    fn choose(self, count: u32, pool: logic::Players) -> logic::PlayerQuestion {
        logic::PlayerQuestion {
            id: None,
            chooser: self,
            count,
            pool,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Choose, PlayerQuestion, Players};
    use crate::terms;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_bits(2));
        assert_eq!(
            player.choose(1, Players::Opponents),
            PlayerQuestion {
                id: None,
                chooser: Some(player),
                count: 1,
                pool: Players::Opponents,
            }
        );
        let nobody: Option<terms::PlayerId> = None;
        let question = nobody.choose(1, Players::Opponents);
        assert_eq!(question.chooser, None);
    }
}
