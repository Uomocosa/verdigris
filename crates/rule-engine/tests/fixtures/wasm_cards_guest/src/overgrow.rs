use vocabulary::prelude::*;

/// Overgrow N (plugin keyword, plugin name `moss`):
/// "Whenever this creature deals combat damage, mill N cards."
///
/// 510.1a/510.1b: an unblocked attacking creature assigns combat damage equal to its
/// power to the defender; 701.17a: "For a player to mill a number of cards, that
/// player puts that many cards from the top of their library into their graveyard."
#[keyword("moss/overgrow")]
pub fn overgrow(n: u32) -> Keyword {
    whenever(THIS.provided(DEAL_COMBAT_DAMAGE), |_| YOU.mill(n))
}

/// "Overgrows": the controller mills by a resolving overgrow ability (608.2).
/// `events::Mill` carries no source, only the milling player, the amount and the
/// `cause`, so the subject is the milling player (`Mill::HOLDER`, 701.17a) and
/// `by_ability(OVERGROW)` is what ties the mill to this keyword.
///
/// Known gap (host): a trigger on this definition does not fire yet when overgrow
/// mills — no host rule pushes provided triggers for a mill. The definition itself
/// is plain data once erased, and crosses the boundary like any other card text.
pub const OVERGROWS: Definition<events::Mill> =
    Definition::new(OVERGROWS_ID, default);

const OVERGROWS_ID: terms::DefinitionId = terms::DefinitionId("moss/overgrows");

fn default() -> Definition {
    let overgrows: Definition<events::Mill> =
        Definition::event::<events::Mill>() & by_ability(OVERGROW);
    overgrows.into()
}
