use crate::logic;
use crate::terms;

/// One named definition: its id and the meaning it carries with it.
///
/// The meaning is already built — it is data, not a function — so a stored
/// reference holds no code and can be written as bytes. Two references are
/// still the same definition when their ids are equal; the meaning takes no
/// part in comparing or hashing.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct DefinitionRef {
    pub id: terms::DefinitionId,
    pub meaning: Box<logic::Condition>,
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
            meaning: Box::new(logic::Condition::True),
        };
        let same_id = DefinitionRef {
            id: terms::DefinitionId("test/first"),
            meaning: Box::new(!logic::Condition::True),
        };
        assert_eq!(first, same_id);
        assert_eq!(
            format!("{first:?}"),
            "DefinitionRef(DefinitionId(\"test/first\"))"
        );
    }
}
