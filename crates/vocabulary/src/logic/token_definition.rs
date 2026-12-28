use crate::logic;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// 111.1.
///
/// Some effects put tokens onto the battlefield. A token is a marker used to represent any
/// permanent that isn’t represented by a card.
#[derive(Clone)]
pub struct TokenDefinition {
    builder: Arc<dyn Fn() -> logic::CardDefinition + Send + Sync>,
}

impl<F: Fn() -> logic::CardDefinition + Send + Sync + 'static> From<F> for TokenDefinition {
    fn from(definition: F) -> Self {
        Self {
            builder: Arc::new(definition),
        }
    }
}

#[rustfmt::skip]
impl PartialEq for TokenDefinition {
    fn eq(&self, other: &Self) -> bool { self.definition() == other.definition() }
}

impl Eq for TokenDefinition {}

#[rustfmt::skip]
impl Hash for TokenDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) { self.definition().name.hash(state); }
}

impl std::fmt::Debug for TokenDefinition {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let pointer = Arc::as_ptr(&self.builder).cast::<()>();
        formatter.debug_tuple("TokenDefinition").field(&format_args!("{pointer:p}")).finish()
    }
}

#[rustfmt::skip]
impl TokenDefinition {
    #[must_use]
    pub fn definition(&self) -> logic::CardDefinition { (self.builder)() }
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
        fn recursive_token() -> logic::CardDefinition {
            logic::CardDefinition::Single(logic::CardFace {
                name: terms::CardName::from("Recursive"),
                cost: logic::Mana::default(),
                stated_colors: Vec::new(),
                type_line: logic::TypeLine::default(),
                power_toughness: None,
                loyalty: None,
                lit_up: Vec::new(),
                text: vec![logic::Ability::from(logic::Effect::from(
                    crate::card_text::create(1, recursive_token),
                ))],
                added_keywords: Vec::new(),
            })
        }

        let soldier: fn() -> logic::CardDefinition = || {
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
        };
        let token = TokenDefinition::from(soldier);
        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(token, TokenDefinition::from(soldier));

        let goblin: fn() -> logic::CardDefinition = || {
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
        };
        assert_ne!(token, TokenDefinition::from(goblin));

        let mut token_hash = std::collections::hash_map::DefaultHasher::new();
        token.hash(&mut token_hash);
        let mut rebuilt_hash = std::collections::hash_map::DefaultHasher::new();
        TokenDefinition::from(soldier).hash(&mut rebuilt_hash);
        assert_eq!(token_hash.finish(), rebuilt_hash.finish());

        let calls = Arc::new(AtomicUsize::new(0));
        let counting_calls = Arc::clone(&calls);
        let lazy = TokenDefinition::from(move || {
            counting_calls.fetch_add(1, Ordering::SeqCst);
            soldier()
        });
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(*lazy.definition().name, "Soldier");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(lazy, lazy.clone());

        let recursive = TokenDefinition::from(recursive_token);
        assert_eq!(*recursive.definition().name, "Recursive");
    }
}
