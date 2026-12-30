use crate::logic;
use crate::terms;

/// What `all(..)` and `each(..)` may be handed.
///
/// A filter names objects, a player word names players. The two words are
/// synonyms; the group they name decides the type, so an object verb cannot
/// take a players group and a players group has no object change (`get(..)`).
pub trait Grouped {
    type Output;

    #[must_use]
    fn grouped(self) -> Self::Output;
}

impl Grouped for logic::Filter {
    type Output = logic::ObjectsGroup;

    fn grouped(self) -> Self::Output {
        logic::ObjectsGroup(self)
    }
}

impl Grouped for logic::Players {
    type Output = logic::PlayersGroup;

    fn grouped(self) -> Self::Output {
        logic::PlayersGroup(self)
    }
}

impl Grouped for logic::You {
    type Output = logic::PlayersGroup;

    fn grouped(self) -> Self::Output {
        logic::PlayersGroup(logic::Players::from(self))
    }
}

impl Grouped for terms::An {
    type Output = logic::PlayersGroup;

    fn grouped(self) -> Self::Output {
        logic::PlayersGroup(*self)
    }
}

impl Grouped for terms::This {
    type Output = logic::ObjectsGroup;

    fn grouped(self) -> Self::Output {
        logic::ObjectsGroup(logic::Filter::from(self))
    }
}

#[cfg(test)]
mod tests {
    use crate::OPPONENT;
    use crate::PLAYER;
    use crate::card_text;
    use crate::creature;
    use crate::logic;

    use super::Grouped;

    #[test]
    fn test_usage() {
        assert_eq!(*card_text::all(creature()), creature());
        assert_eq!(*card_text::each(creature()), creature());
        assert_eq!(*card_text::all(OPPONENT), logic::Players::Opponents);
        assert_eq!(*card_text::each(PLAYER), logic::Players::All);
        assert_eq!(creature().grouped(), card_text::all(creature()));
    }
}
