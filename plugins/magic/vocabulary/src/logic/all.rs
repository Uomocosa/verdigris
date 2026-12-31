use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// Every card a rule asked the game for, for example with `game.all(creature())`
/// (704.5f).
#[derive(Debug, Clone, PartialEq, Default, Deref)]
pub struct All {
    pub cards: Vec<terms::Card>,
}

#[atomic_delegates]
impl All {
    /// Group the cards: a card joins the first group whose first card satisfies `same`
    /// with it, so grouping is by the whole set, not only neighbours (704.5j).
    #[must_use]
    pub fn group_by<F: Fn(&terms::Card, &terms::Card) -> bool>(&self, same: F) -> logic::Groups {}

    /// The one card that got what these cards share latest (704.5k: the one that
    /// has had the world supertype for the shortest amount of time); on a tie
    /// there is none.
    #[must_use]
    pub fn newest(&self) -> Vec<terms::Card> {}

    /// Every card here except `kept`, in the order they were asked for (704.5k:
    /// all but the newest are put into their owners' graveyards).
    #[must_use]
    pub fn except(self, kept: &[terms::Card]) -> Self {}
}

// no test_usage necessary
