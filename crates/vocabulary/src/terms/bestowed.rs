use crate::logic;
use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 702.103b
///
/// As a spell cast bestowed is put onto the stack, it becomes an Aura enchantment and gains
/// enchant creature. It is a bestowed Aura spell, and the permanent it becomes as it resolves
/// will be a bestowed Aura. These effects last until the spell or the permanent it becomes
/// ceases to be bestowed (see rules 702.103e–g). Because the spell is an Aura spell, its
/// controller must choose a legal target for that spell as defined by its enchant creature
/// ability and rule 601.2c. See also rule 303.4.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Bestowed(pub terms::KeywordId);

impl logic::ComponentIdentity for Bestowed {
    const ID: terms::ComponentId = terms::ComponentId("bestowed");
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::Bestowed;

    #[test]
    fn test_usage() {
        let bestowed = Bestowed(terms::KeywordId("702.103a/bestow"));
        assert_eq!(*bestowed, terms::KeywordId("702.103a/bestow"));
        assert_eq!(bestowed, Bestowed(terms::KeywordId("702.103a/bestow")));
    }
}
