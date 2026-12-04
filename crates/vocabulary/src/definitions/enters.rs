use crate::prelude::*;

/// 603.6a
///
/// Enters-the-battlefield abilities trigger when a permanent enters the battlefield. These
/// are written, “When [this object] enters, . . . ” or “Whenever a [type] enters, . . .” Each time
/// an event puts one or more permanents onto the battlefield, all permanents on the battlefield
/// (including the newcomers) are checked for any enters-the-battlefield triggers that match the
/// event.
pub const ENTERS: logic::Definition<events::EnterTheBattlefield> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("603.6a/enters");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::EnterTheBattlefield>()
}
