use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use std::marker::PhantomData;

#[path = "role_set.rs"]
pub mod role_set;

pub use role_set::{NoRoles, RoleSet};

/// A CR-defined term ("attacks", "attacks alone"), or several combined with `&` / `|` / `!`.
///
/// Each named definition is a const in its own file under `src/definitions/`, used bare
/// (`ATTACKS_ALONE`); its default meaning is the `default()` fn in that same file. A card widens it
/// with `counts_as`. `E` is the type-level set of roles of the event that backs the definition;
/// card data holds a plain `Condition`, never a role handle.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Definition<E: RoleSet = NoRoles>(#[deref] logic::Condition, PhantomData<fn() -> E>);

#[rustfmt::skip]
impl<E: RoleSet> Definition<E> {
    /// A named definition whose default meaning is built by `default`. The default is stored
    /// erased, so definitions backed by different role sets share one registry type.
    #[must_use]
    pub const fn new(id: terms::DefinitionId, default: fn() -> Definition) -> Self {
        Self(logic::Condition::Defines(logic::DefinitionRef { id, default }), PhantomData)
    }

    /// The moment an event of type `Ev` happens to the subject (its holder).
    #[must_use]
    pub const fn event<Ev: logic::event::Event>() -> Self {
        Self(logic::Condition::EventIs(Ev::ID, Ev::HOLDER), PhantomData)
    }

    /// The moment an event of type `Ev` happens, with `holder` (not `Ev::HOLDER`) as the subject.
    #[must_use]
    pub const fn event_by<Ev: logic::event::Event>(holder: terms::ArgId) -> Self {
        Self(logic::Condition::EventIs(Ev::ID, terms::ArgRef::Arg(holder)), PhantomData)
    }
}

#[atomic_delegates]
impl<E: RoleSet> Definition<E> {
    /// The rule change "the subject also counts as this definition when `when` holds", held by the
    /// argument of the definition's event that holds the subject.
    #[must_use]
    pub fn widened(&self, when: logic::Condition) -> terms::Modification {}

    /// Every event this definition is about, with the argument that holds the subject,
    /// read through the defaults of the named definitions inside it.
    #[must_use]
    pub fn events(&self) -> Vec<(terms::EventId, terms::ArgRef)> {}
}

impl<E: RoleSet> Definition<E> {
    /// The named definition this is, if it is exactly one (not a combination).
    #[must_use]
    pub const fn named(&self) -> Option<logic::DefinitionRef> {
        match self {
            Self(logic::Condition::Defines(named), _) => Some(*named),
            _ => None,
        }
    }
}

#[rustfmt::skip]
impl<E: RoleSet> Definition<E> {
    /// The same definition with its role set forgotten, for stored card data.
    #[must_use]
    pub fn erase(self) -> Definition { Definition((*self).clone(), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> From<logic::Condition> for Definition<E> {
    fn from(condition: logic::Condition) -> Self { Self(condition, PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> From<Definition<E>> for logic::Condition {
    fn from(definition: Definition<E>) -> Self { (*definition).clone() }
}

#[rustfmt::skip]
impl<E: RoleSet> From<Definition<E>> for logic::DefinitionRef {
    fn from(definition: Definition<E>) -> Self { definition.named().unwrap_or(Self::NEVER) }
}

#[rustfmt::skip]
impl<E: logic::event::Event + RoleSet> From<Definition<E>> for Definition {
    fn from(definition: Definition<E>) -> Self { Self((*definition).clone(), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::Not for Definition<E> {
    type Output = Self;
    fn not(self) -> Self { Self(!(*self).clone(), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::BitAnd<logic::Condition> for Definition<E> {
    type Output = Self;
    fn bitand(self, rhs: logic::Condition) -> Self { Self((*self).clone() & rhs, PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet, F: RoleSet> std::ops::BitAnd<Definition<F>> for Definition<E> {
    type Output = Self;
    fn bitand(self, rhs: Definition<F>) -> Self { Self((*self).clone() & (*rhs).clone(), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::BitOr<logic::Condition> for Definition<E> {
    type Output = Definition;
    fn bitor(self, rhs: logic::Condition) -> Definition { Definition((*self).clone() | rhs, PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet, F: RoleSet> std::ops::BitOr<Definition<F>> for Definition<E> {
    type Output = Definition;
    fn bitor(self, rhs: Definition<F>) -> Definition { Definition((*self).clone() | (*rhs).clone(), PhantomData) }
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS;
    use crate::ATTACKS_ALONE;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::Definition;

    #[test]
    fn test_usage() {
        let two_attackers = card_text::count(card_text::attacking()).is(card_text::exactly(2));
        assert_eq!(
            *(ATTACKS & two_attackers.clone()),
            logic::Condition::from(ATTACKS) & two_attackers
        );
        assert_eq!(
            *(ATTACKS | !ATTACKS_ALONE),
            logic::Condition::from(ATTACKS) | !logic::Condition::from(ATTACKS_ALONE)
        );
        assert_eq!(
            Definition::<logic::NoRoles>::event::<events::Attack>(),
            Definition::from(logic::Condition::EventIs(
                terms::EventId("508.1a/attack"),
                terms::ArgRef::Arg(events::Attack::ATTACKER)
            ))
        );
    }

    #[test]
    fn a_typed_definition_erases_to_its_named_identity() {
        const TYPED: Definition<events::Attack> = Definition::new(
            terms::DefinitionId("test/typed-attack"),
            Definition::event::<events::Attack>,
        );
        let erased: Definition = TYPED.into();
        assert_eq!(erased.named(), TYPED.named());
    }
}
