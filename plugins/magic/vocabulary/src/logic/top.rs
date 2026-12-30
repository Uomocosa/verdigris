use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// `top(n)`: the top `n` cards of a zone, as a rule names what it mills (701.17a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Top(pub u32);

#[atomic_delegates]
impl Top {
    /// The top cards of `zone`: `top(5).of(LIBRARY.of(player))`.
    #[must_use]
    pub fn of(self, zone: impl Into<terms::Zone>) -> logic::PutObjects {}
}
