use derive_more::Deref;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Happened(pub rules::EventPattern);

impl Happened {
    #[must_use]
    pub fn this_turn(self) -> rules::Condition {
        let Self(pattern) = self;
        rules::Condition::Happened(pattern, rules::Window::ThisTurn)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::rules;

    #[test]
    fn test_usage() {
        let happened = rules::happened(card_text::creature().died());
        assert_eq!(*happened, card_text::creature().died());
        assert_eq!(
            happened.this_turn(),
            rules::Condition::Happened(card_text::creature().died(), rules::Window::ThisTurn,)
        );
    }
}
