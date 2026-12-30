use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// A rule's `put(objects)`, waiting for its destination: `put(top(5).of(...)).into(..)`.
/// (A card's `put` is a [`logic::PutEffect`] instead; see [`logic::PutArg`].)
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct Put(pub logic::PutObjects);

#[atomic_delegates]
impl Put {
    /// Move the objects into `zone`, as one [`logic::Action::Put`] of an
    /// [`logic::Outcome`].
    #[must_use]
    pub fn into(self, zone: terms::Zone) -> logic::Outcome {}
}
