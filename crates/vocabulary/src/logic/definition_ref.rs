use crate::logic;
use crate::terms;

/// One named definition: its id and the fn in its own file that builds its default meaning.
///
/// Two references are the same definition when their ids are equal; the default is read through
/// the id's file, so it takes no part in comparing or hashing.
#[derive(Clone, Copy)]
pub struct DefinitionRef {
    pub id: terms::DefinitionId,
    pub default: fn() -> logic::Definition,
}

impl DefinitionRef {
    /// A combined definition has no name of its own, so it cannot be asked for by reference.
    pub const NEVER: Self = Self {
        id: terms::DefinitionId("logic/never"),
        default: || logic::Definition::from(!logic::Condition::True),
    };
}

#[rustfmt::skip]
impl PartialEq for DefinitionRef {
    fn eq(&self, other: &Self) -> bool { self.id == other.id }
}

impl Eq for DefinitionRef {}

#[rustfmt::skip]
impl std::hash::Hash for DefinitionRef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { self.id.hash(state); }
}

#[rustfmt::skip]
impl std::fmt::Debug for DefinitionRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_tuple("DefinitionRef").field(&self.id).finish() }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::DefinitionRef;

    #[test]
    fn test_usage() {
        let first = DefinitionRef {
            id: terms::DefinitionId("test/first"),
            default: || logic::Definition::from(logic::Condition::True),
        };
        let same_id = DefinitionRef {
            id: terms::DefinitionId("test/first"),
            default: || logic::Definition::from(!logic::Condition::True),
        };
        assert_eq!(first, same_id);
        assert_eq!(
            format!("{first:?}"),
            "DefinitionRef(DefinitionId(\"test/first\"))"
        );
    }
}
