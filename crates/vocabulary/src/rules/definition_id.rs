use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct DefinitionId(pub &'static str);

pub const LETHAL_DAMAGE: DefinitionId = DefinitionId("glossary/lethal-damage");

#[atomic_delegates]
impl DefinitionId {
    #[must_use]
    pub fn definition(self, condition: rules::Condition) -> rules::Definition {}
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::rules;

    use super::DefinitionId;
    use super::LETHAL_DAMAGE;

    #[test]
    fn test_usage() {
        let id = DefinitionId("glossary/lethal-damage");
        assert_eq!(LETHAL_DAMAGE, DefinitionId("glossary/lethal-damage"));
        let built = id.definition(!rules::has::<terms::Tapped>());
        assert_eq!(built.id, DefinitionId("glossary/lethal-damage"));
        assert_eq!(built.condition, !rules::has::<terms::Tapped>());
    }
}
