use std::ops::Deref;

use crate::logic;
use crate::terms;

/// “Defending player” (508.5): in card text the role of that player (an `ArgRef`), and the state a
/// rule gives one (`becomes(DEFENDING_PLAYER)`, 507.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DefendingPlayer;

#[rustfmt::skip]
impl Deref for DefendingPlayer {
    type Target = terms::ArgRef;

    fn deref(&self) -> &terms::ArgRef { &terms::arg_ref::DEFENDING_PLAYER }
}

impl<T> logic::Becomes<DefendingPlayer> for Option<T>
where
    T: logic::Becomes<logic::State, Output = logic::Outcome>,
{
    type Output = logic::Outcome;

    fn becomes(self, _receiver: DefendingPlayer) -> logic::Outcome {
        self.becomes(logic::State::of::<terms::DefendingPlayer>())
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Becomes, DefendingPlayer};
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(*DefendingPlayer, terms::arg_ref::DEFENDING_PLAYER);
        let chosen = Some(terms::PlayerId(Entity::from_bits(1)));
        assert_eq!(chosen.becomes(DefendingPlayer).actions.len(), 1);
    }
}
