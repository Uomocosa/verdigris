use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Happened(pub logic::EventPattern);

impl Happened {
    #[must_use]
    pub fn this_turn(self) -> logic::Condition {
        let Self(pattern) = self;
        logic::Condition::Happened(pattern, terms::Window::ThisTurn)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        let happened = card_text::happened(card_text::creature().died());
        assert_eq!(*happened, card_text::creature().died());
        assert_eq!(
            happened.this_turn(),
            logic::Condition::Happened(card_text::creature().died(), terms::Window::ThisTurn,)
        );
    }
}
