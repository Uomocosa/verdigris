use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use std::marker::PhantomData;

#[path = "role_set.rs"]
pub mod role_set;

pub use role_set::{NoRoles, RoleSet};

/// What a definition is made of: a named meaning not yet built, or a condition already built.
///
/// A named definition is a constant, so it cannot build its boxed meaning at
/// compile time; it keeps the `default` fn in its own file until it is turned
/// into a condition, and that conversion builds the meaning. The stored forms
/// are all plain data by type: `TriggerEvent::Provided` and `CountsAsDefinition`
/// hold the condition a definition turns into, whose `DefinitionRef` carries
/// the meaning as data, so nothing stored can hold the `default` fn.
#[derive(Clone)]
enum Data {
    Named {
        id: terms::DefinitionId,
        default: fn() -> Definition,
    },
    Condition(logic::Condition),
}

/// A CR-defined term ("attacks", "attacks alone"), or several combined with `&` / `|` / `!`.
///
/// Each named definition is a const in its own file under `src/definitions/`, used bare
/// (`ATTACK_ALONE`); its default meaning is the `default()` fn in that same file. A card widens it
/// with `counts_as`. `E` is the type-level set of roles of the event that backs the definition;
/// card data holds a plain `Condition`, never a role handle.
#[derive(Clone)]
pub struct Definition<E: RoleSet = NoRoles>(Data, PhantomData<fn() -> E>);

#[rustfmt::skip]
impl<E: RoleSet> Definition<E> {
    /// A named definition whose default meaning is built by `default`. The default is stored
    /// erased, so definitions backed by different role sets share one registry type. The boxed
    /// meaning is built only when this definition is turned into a condition.
    #[must_use]
    pub const fn new(id: terms::DefinitionId, default: fn() -> Definition) -> Self {
        Self(Data::Named { id, default }, PhantomData)
    }

    /// The moment an event of type `Ev` happens to the subject (its holder).
    #[must_use]
    pub const fn event<Ev: logic::event::Event>() -> Self {
        Self(Data::Condition(logic::Condition::EventIs(Ev::ID, Ev::HOLDER)), PhantomData)
    }

    /// The moment an event of type `Ev` happens, with `holder` (not `Ev::HOLDER`) as the subject.
    #[must_use]
    pub const fn event_by<Ev: logic::event::Event>(holder: terms::ArgId) -> Self {
        Self(Data::Condition(logic::Condition::EventIs(Ev::ID, terms::ArgRef::Arg(holder))), PhantomData)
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
    /// This definition as a condition, building the boxed meaning of a named
    /// definition on the way (`Condition::Defines` for a bare named one).
    #[must_use]
    pub fn condition(&self) -> logic::Condition {
        let Self(data, _) = self;
        match data {
            Data::Named { id, default } => logic::Condition::Defines(logic::DefinitionRef {
                id: *id,
                meaning: Box::new(default().condition()),
            }),
            Data::Condition(condition) => condition.clone(),
        }
    }

    /// The id of the named definition this is, if it is exactly one (not a combination).
    #[must_use]
    pub const fn id(&self) -> Option<terms::DefinitionId> {
        let Self(data, _) = self;
        match data {
            Data::Named { id, .. } => Some(*id),
            Data::Condition(logic::Condition::Defines(named)) => Some(named.id),
            Data::Condition(_) => None,
        }
    }

    /// The named definition this is, with its meaning built, if it is exactly one.
    #[must_use]
    pub fn named(&self) -> Option<logic::DefinitionRef> {
        match self.condition() {
            logic::Condition::Defines(named) => Some(named),
            _ => None,
        }
    }
}

#[rustfmt::skip]
impl<E: RoleSet> Definition<E> {
    /// The same definition with its role set forgotten, for stored card data: a named
    /// definition is turned into its condition, so nothing stored keeps the `default` fn.
    #[must_use]
    pub fn erase(self) -> Definition { Definition(Data::Condition(self.condition()), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> From<logic::Condition> for Definition<E> {
    fn from(condition: logic::Condition) -> Self { Self(Data::Condition(condition), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> From<Definition<E>> for logic::Condition {
    fn from(definition: Definition<E>) -> Self { definition.condition() }
}

#[rustfmt::skip]
impl<E: RoleSet> From<Definition<E>> for logic::DefinitionRef {
    fn from(definition: Definition<E>) -> Self { definition.named().unwrap_or_else(|| Self { id: terms::DefinitionId("logic/never"), meaning: Box::new(!logic::Condition::True) }) }
}

#[rustfmt::skip]
impl<E: logic::event::Event + RoleSet> From<Definition<E>> for Definition {
    fn from(definition: Definition<E>) -> Self { definition.erase() }
}

#[rustfmt::skip]
impl<E: RoleSet> PartialEq for Definition<E> {
    fn eq(&self, other: &Self) -> bool { self.condition() == other.condition() }
}

impl<E: RoleSet> Eq for Definition<E> {}

#[rustfmt::skip]
impl<E: RoleSet> std::hash::Hash for Definition<E> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { self.condition().hash(state); }
}

#[rustfmt::skip]
impl<E: RoleSet> std::fmt::Debug for Definition<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_tuple("Definition").field(&self.condition()).finish() }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::Not for Definition<E> {
    type Output = Self;
    fn not(self) -> Self { Self(Data::Condition(!self.condition()), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::BitAnd<logic::Condition> for Definition<E> {
    type Output = Self;
    fn bitand(self, rhs: logic::Condition) -> Self { Self(Data::Condition(self.condition() & rhs), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet, F: RoleSet> std::ops::BitAnd<Definition<F>> for Definition<E> {
    type Output = Self;
    fn bitand(self, rhs: Definition<F>) -> Self { self & rhs.condition() }
}

#[rustfmt::skip]
impl<E: RoleSet> std::ops::BitOr<logic::Condition> for Definition<E> {
    type Output = Definition;
    fn bitor(self, rhs: logic::Condition) -> Definition { Definition(Data::Condition(self.condition() | rhs), PhantomData) }
}

#[rustfmt::skip]
impl<E: RoleSet, F: RoleSet> std::ops::BitOr<Definition<F>> for Definition<E> {
    type Output = Definition;
    fn bitor(self, rhs: Definition<F>) -> Definition { self | rhs.condition() }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::ATTACK_ALONE;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::Definition;

    #[test]
    fn test_usage() {
        let two_attackers = card_text::count(card_text::attacking()).is(card_text::exactly(2));
        assert_eq!(
            (ATTACK & two_attackers.clone()).condition(),
            logic::Condition::from(ATTACK) & two_attackers
        );
        assert_eq!(
            (ATTACK | !ATTACK_ALONE).condition(),
            logic::Condition::from(ATTACK) | !logic::Condition::from(ATTACK_ALONE)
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
