use crate::logic;
use crate::terms;
use derive_more::Deref;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct If(pub terms::All);

#[rustfmt::skip]
impl If {
    #[must_use]
    pub fn would<E: rules::traits::event::Event>(self) -> logic::Would<E> {
        logic::Would::of(&*self)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    use crate::creature;
    use crate::events;
    use crate::rules::traits::event::Event;

    #[test]
    fn test_usage() {
        let conditional = card_text::if_a(creature());
        assert_eq!(*conditional, card_text::all(creature()));
        let would: logic::Would<events::Draw> = conditional.would();
        assert_eq!(would, logic::Would::of(creature()));
        assert_eq!(would.holder, events::Draw::HOLDER);
    }
}
