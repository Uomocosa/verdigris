use crate::logic;
use crate::terms;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct DefinitionId(pub &'static str);

pub const LETHAL_DAMAGE: DefinitionId = DefinitionId("glossary/lethal-damage");

#[atomic_delegates]
impl DefinitionId {
    #[must_use]
    pub fn definition(self, condition: logic::Condition) -> terms::Definition {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::terms;

    use super::DefinitionId;
    use super::LETHAL_DAMAGE;

    #[test]
    fn test_usage() {
        let id = DefinitionId("glossary/lethal-damage");
        assert_eq!(LETHAL_DAMAGE, DefinitionId("glossary/lethal-damage"));
        let built = id.definition(!card_text::has::<terms::Tapped>());
        assert_eq!(built.id, DefinitionId("glossary/lethal-damage"));
        assert_eq!(built.condition, !card_text::has::<terms::Tapped>());
    }
}
