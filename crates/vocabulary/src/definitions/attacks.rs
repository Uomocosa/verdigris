use crate::events;
use crate::logic;
use crate::terms;

/// 508.3a An ability that reads “Whenever [a creature] attacks, . . .” triggers if that creature
/// is declared as an attacker.
pub const ATTACKS: logic::Definition<events::Attack> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("508.3a/attacks");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::Attack>()
}
