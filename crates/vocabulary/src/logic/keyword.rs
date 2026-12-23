use crate::terms;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegate;

use crate::logic::keyword_params::KeywordParams;

type KeywordAbilities = Arc<dyn Fn(&dyn KeywordParams) -> Vec<terms::Modification> + Send + Sync>;

/// 702.1.
///
/// Most abilities describe exactly what they do in the card’s rules text. Some, though, are very
/// common or would require too much space to define on the card. In these cases, the object lists
/// only the name of the ability as a “keyword”; sometimes reminder text summarizes the game rule.
#[derive(Clone)]
pub struct Keyword {
    pub id: terms::KeywordId,
    pub(crate) params: Arc<dyn KeywordParams>,
    pub(crate) abilities: KeywordAbilities,
    pub(crate) per_instance: bool,
}

impl Keyword {
    #[must_use]
    pub fn from_plain(id: terms::KeywordId, abilities: fn() -> Vec<terms::Modification>) -> Self {
        Self {
            id,
            params: Arc::new(()),
            abilities: Arc::new(move |_| abilities()),
            per_instance: false,
        }
    }

    /// Marks a keyword whose rule says each instance works separately (113.2c), so a second
    /// instance on the same object is kept and expands again, instead of being deduplicated
    /// like a redundant keyword (702.9c).
    #[must_use]
    pub const fn per_instance(mut self) -> Self {
        self.per_instance = true;
        self
    }

    #[must_use]
    pub fn from_params<P>(
        id: terms::KeywordId,
        params: P,
        abilities: fn(&P) -> Vec<terms::Modification>,
    ) -> Self
    where
        P: KeywordParams + Clone,
    {
        Self {
            id,
            params: Arc::new(params),
            abilities: Arc::new(move |params: &dyn KeywordParams| {
                params.as_any().downcast_ref::<P>().map_or_else(Vec::new, abilities)
            }),
            per_instance: false,
        }
    }

    /// A keyword whose data is all it says, with no abilities of its own (enchant, backup, morph).
    #[must_use]
    pub fn from_data<P>(id: terms::KeywordId, params: P) -> Self
    where
        P: KeywordParams + Clone,
    {
        Self::from_params(id, params, |_| Vec::new())
    }
}

#[rustfmt::skip]
impl PartialEq for Keyword {
    fn eq(&self, other: &Self) -> bool { self.id == other.id && self.params.dyn_eq(other.params.as_ref()) }
}

impl Eq for Keyword {}

impl std::hash::Hash for Keyword {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.params.dyn_hash(state);
    }
}

impl std::fmt::Debug for Keyword {
    #[atomic_delegate(Keyword, Debug)]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {}
}

#[rustfmt::skip]
impl Keyword {
    /// True when a second instance of this keyword must be kept (113.2c).
    #[must_use]
    pub const fn counts_instances(&self) -> bool { self.per_instance }

    #[must_use]
    pub fn abilities(&self) -> Vec<terms::Modification> { (self.abilities)(self.params.as_ref()) }

    #[must_use]
    pub fn params<P: 'static>(&self) -> Option<&P> { self.params.as_any().downcast_ref::<P>() }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::Keyword;

    #[test]
    fn test_usage() {
        let plain = Keyword::from_plain(terms::KeywordId("test/plain"), Vec::new);
        assert_eq!(plain.id, terms::KeywordId("test/plain"));
        assert_eq!(plain.abilities(), Vec::new());
        assert_eq!(plain.params::<()>(), Some(&()));
    }
}
