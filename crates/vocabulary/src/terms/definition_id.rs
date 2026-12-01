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
