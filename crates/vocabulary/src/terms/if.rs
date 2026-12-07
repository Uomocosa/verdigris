use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The objects a replacement effect watches.
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct If(pub terms::All);

#[rustfmt::skip]
impl If {
    #[must_use]
    pub fn would<E: logic::event::Event + logic::RoleSet>(self, definition: logic::Definition<E>) -> logic::Would<E> {
        logic::Would::of(&*self, definition)
    }
}
