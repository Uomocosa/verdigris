use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// A CR-defined term ("attacks", "attacks alone"), or several combined with `&` / `|` / `!`.
///
/// Each named definition is a const in its own file under `src/definitions/`, used bare
/// (`ATTACKS_ALONE`); its default meaning is the `default()` fn in that same file. A card widens it
/// with `counts_as`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Definition(logic::Condition);

#[rustfmt::skip]
impl Definition {
    /// A named definition whose default meaning is built by `default`.
    #[must_use]
    pub const fn new(id: terms::DefinitionId, default: fn() -> Self) -> Self {
        Self(logic::Condition::Defines(logic::DefinitionRef { id, default }))
    }

    /// The moment an event of type `E` happens to the subject (its holder).
    #[must_use]
    pub const fn event<E: logic::event::Event>() -> Self {
        Self(logic::Condition::EventIs(E::ID, E::HOLDER))
    }

    /// The moment an event of type `E` happens, with `holder` (not `E::HOLDER`) as the subject.
    #[must_use]
    pub const fn event_by<E: logic::event::Event>(holder: terms::ArgId) -> Self {
        Self(logic::Condition::EventIs(E::ID, terms::ArgRef::Arg(holder)))
    }
}

#[atomic_delegates]
impl Definition {
    /// Every event this definition is about, with the argument that holds the subject,
    /// read through the defaults of the named definitions inside it.
    #[must_use]
    pub fn events(&self) -> Vec<(terms::EventId, terms::ArgRef)> {}

    /// The rule change "the subject also counts as this definition when `when` holds", held by the
    /// argument of the definition's event that holds the subject.
    #[must_use]
    pub fn widened(&self, when: logic::Condition) -> terms::Modification {}
}

impl Definition {
    /// The named definition this is, if it is exactly one (not a combination).
    #[must_use]
    pub const fn named(&self) -> Option<logic::DefinitionRef> {
        match self {
            Self(logic::Condition::Defines(named)) => Some(*named),
            _ => None,
        }
    }
}

#[rustfmt::skip]
impl From<logic::Condition> for Definition {
    fn from(condition: logic::Condition) -> Self { Self(condition) }
}

#[rustfmt::skip]
impl From<Definition> for logic::Condition {
    fn from(definition: Definition) -> Self { (*definition).clone() }
}

#[rustfmt::skip]
impl std::ops::Not for Definition {
    type Output = Self;
    fn not(self) -> Self { Self(!(*self).clone()) }
}

#[rustfmt::skip]
impl<R: Into<Self>> std::ops::BitAnd<R> for Definition {
    type Output = Self;
    fn bitand(self, rhs: R) -> Self { Self((*self).clone() & (*rhs.into()).clone()) }
}

#[rustfmt::skip]
impl<R: Into<Self>> std::ops::BitOr<R> for Definition {
    type Output = Self;
    fn bitor(self, rhs: R) -> Self { Self((*self).clone() | (*rhs.into()).clone()) }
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
            Definition::event::<events::Attack>(),
            Definition::from(logic::Condition::EventIs(
                terms::EventId("508.1a/attack"),
                terms::ArgRef::Arg(events::Attack::ATTACKER)
            ))
        );
    }
}
