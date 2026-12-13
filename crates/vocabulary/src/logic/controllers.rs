use crate::logic;
use crate::terms;

/// Whose control is being asked about: a relative player set, or the controller of a role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Controllers {
    Players(logic::Players),
    Role(terms::ArgRef),
}

#[rustfmt::skip]
impl From<logic::Players> for Controllers {
    fn from(players: logic::Players) -> Self { Self::Players(players) }
}

#[rustfmt::skip]
impl From<logic::You> for Controllers {
    fn from(_: logic::You) -> Self { Self::Players(logic::Players::You) }
}

#[rustfmt::skip]
impl From<terms::ArgRef> for Controllers {
    fn from(role: terms::ArgRef) -> Self { Self::Role(role) }
}

#[rustfmt::skip]
impl From<terms::ArgId> for Controllers {
    fn from(id: terms::ArgId) -> Self { Self::Role(terms::ArgRef::Arg(id)) }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::Controllers;

    #[test]
    fn test_usage() {
        let from_players = Controllers::from(logic::Players::You);
        assert_eq!(from_players, Controllers::Players(logic::Players::You));
    }
}
