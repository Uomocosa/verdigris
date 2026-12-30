use atomic_delegate_macros::atomic_delegates;

use crate::logic;

/// What a plugin says about the cards, in the order it said it.
///
/// A plugin fills it with `add`, `replace` and `remove` and hands it over
/// whole; the host applies it to its list of known cards, whole or not at all.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cards {
    pub requests: Vec<logic::CardRequest>,
}

#[rustfmt::skip]
impl Cards {
    pub fn add(&mut self, definition: logic::CardDefinition) { self.requests.push(logic::CardRequest::Add(definition)); }
    pub fn replace(&mut self, definition: logic::CardDefinition) { self.requests.push(logic::CardRequest::Replace(definition)); }
}

#[atomic_delegates]
impl Cards {
    /// A card that is not there any more, named as printed.
    pub fn remove(&mut self, name: &str) {}
}

#[cfg(test)]
mod tests {
    use crate::logic::{CardRequest, Cards};
    use crate::testing::GRIZZLY_BEARS;

    #[test]
    fn test_usage() {
        let bears = (GRIZZLY_BEARS.definition)();
        let mut cards = Cards::default();
        cards.add(bears.clone());
        cards.replace(bears.clone());
        assert_eq!(
            cards.requests,
            [CardRequest::Add(bears.clone()), CardRequest::Replace(bears)]
        );
    }
}
