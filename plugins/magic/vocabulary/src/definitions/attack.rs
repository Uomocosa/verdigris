use crate::prelude::*;

/// 508.3a An ability that reads “Whenever [a creature] attacks, . . .” triggers if that creature
/// is declared as an attacker.
#[definition("508.3a/attack")]
pub fn attack() -> Definition<events::Attack> {
    events::Attack::happens()
}
