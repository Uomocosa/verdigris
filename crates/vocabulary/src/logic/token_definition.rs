use crate::logic;
use std::hash::{Hash, Hasher};

/// 111.1.
///
/// Some effects put tokens onto the battlefield. A token is a marker used to represent any
/// permanent that isn’t represented by a card.
///
/// # Notes
///
/// Plain data: the built `CardDefinition`, boxed once when the token is
/// named (`create(2, servo_token)` calls `servo_token` there and then), so
/// card data holds no function. A token whose text creates itself cannot
/// be built this way; a self-copying token is `create(1, copy_of(THIS))`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenDefinition {
    definition: Box<logic::CardDefinition>,
}

impl<F: Fn() -> logic::CardDefinition + Send + Sync + 'static> From<F> for TokenDefinition {
    fn from(definition: F) -> Self {
        Self {
            definition: Box::new(definition()),
        }
    }
}

#[rustfmt::skip]
impl Hash for TokenDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) { self.definition.name.hash(state); }
}

#[rustfmt::skip]
impl TokenDefinition {
    #[must_use]
    pub fn definition(&self) -> &logic::CardDefinition { &self.definition }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;
    use std::hash::{Hash, Hasher};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::TokenDefinition;

    #[test]
    fn test_usage() {
        fn soldier() -> logic::CardDefinition {
            logic::CardDefinition::Single(logic::CardFace {
                name: terms::CardName::from("Soldier"),
                cost: logic::Mana::default(),
                stated_colors: Vec::new(),
                type_line: logic::TypeLine::default(),
                power_toughness: None,
                loyalty: None,
                lit_up: Vec::new(),
                text: Vec::new(),
                added_keywords: Vec::new(),
            })
        }
        fn goblin() -> logic::CardDefinition {
            logic::CardDefinition::Single(logic::CardFace {
                name: terms::CardName::from("Goblin"),
                cost: logic::Mana::default(),
                stated_colors: Vec::new(),
                type_line: logic::TypeLine::default(),
                power_toughness: None,
                loyalty: None,
                lit_up: Vec::new(),
                text: Vec::new(),
                added_keywords: Vec::new(),
            })
        }
        let token = TokenDefinition::from(soldier);
        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(token, TokenDefinition::from(soldier));

        assert_ne!(token, TokenDefinition::from(goblin));

        let mut token_hash = std::collections::hash_map::DefaultHasher::new();
        token.hash(&mut token_hash);
        let mut rebuilt_hash = std::collections::hash_map::DefaultHasher::new();
        TokenDefinition::from(soldier).hash(&mut rebuilt_hash);
        assert_eq!(token_hash.finish(), rebuilt_hash.finish());

        let calls = Arc::new(AtomicUsize::new(0));
        let counting_calls = Arc::clone(&calls);
        let eager = TokenDefinition::from(move || {
            counting_calls.fetch_add(1, Ordering::SeqCst);
            soldier()
        });
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(*eager.definition().name, "Soldier");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(eager, eager.clone());
    }
}
