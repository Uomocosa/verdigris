use crate::terms;
use derive_more::Deref;

/// The library: an owned zone (400.1).
///
/// Named apart from the other owned zones because a put into a library must say where in it
/// the card goes (401.4), while a put into a hand or a graveyard needs no position.
///
/// ```
/// use magic_vocabulary::{terms, LIBRARY};
///
/// let library = LIBRARY.of(terms::arg_ref::OWNER);
/// assert!(matches!(library, terms::Library { .. }));
/// ```
///
/// A library is not a plain zone: the put words that need a position take it, and
/// `put(..).into(..)` does not accept it:
///
/// ```compile_fail
/// use magic_vocabulary::{card_text, creature, LIBRARY, terms::arg_ref::OWNER};
///
/// let _ = card_text::put(card_text::target(1, creature())).into(LIBRARY.of(OWNER));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct LibraryName(terms::ZoneName);

impl LibraryName {
    #[must_use]
    pub const fn new(name: terms::ZoneName) -> Self {
        Self(name)
    }
}

#[rustfmt::skip]
impl LibraryName {
    /// The library named by card text; CR 400.3 decides the object's actual owner at rule time.
    #[must_use]
    pub fn of(self, player: impl Into<terms::Subject>) -> terms::Library { terms::Library { of: player.into() } }
}

// no test_usage necessary
