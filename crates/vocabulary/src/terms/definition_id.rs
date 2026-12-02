use crate::logic;
use crate::terms;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// The name of a definition a card can refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct DefinitionId(pub &'static str);

/// The definition of lethal damage.
pub const LETHAL_DAMAGE: DefinitionId = DefinitionId("glossary/lethal-damage");

#[atomic_delegates]
impl DefinitionId {
    #[must_use]
    pub fn definition(self, condition: logic::Condition) -> terms::Definition {}
}
