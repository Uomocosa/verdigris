use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 718.3b
///
/// Both a prototyped spell and the permanent it becomes have only its alternative set of
/// power, toughness, and mana cost characteristics. If that mana cost includes one or more
/// colored mana symbols, the spell and the permanent it becomes are also that color or colors
/// (see rule 105.2).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Prototyped(pub terms::KeywordId);

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::Prototyped;

    #[test]
    fn test_usage() {
        let prototyped = Prototyped(terms::KeywordId("702.160a/prototype"));
        assert_eq!(*prototyped, terms::KeywordId("702.160a/prototype"));
        assert_eq!(
            prototyped,
            Prototyped(terms::KeywordId("702.160a/prototype"))
        );
    }
}
