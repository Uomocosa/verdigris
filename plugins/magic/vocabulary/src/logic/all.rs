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
}

// no test_usage necessary
