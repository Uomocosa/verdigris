use crate::prelude::*;

/// 702.72c
///
/// A permanent is “championed” by another permanent if the latter exiles the former as the
/// direct result of a champion ability.
///
/// # Notes
///
/// This default is pair-scoped, for card text like “championed with this creature”: the exile
/// must be recorded for this ability’s own linked pair (`this_way()`, 607.2b), so the watching
/// permanent is the championing permanent’s own pair-mate. The general case is not modelled:
/// A permanent is “championed” by another permanent if the latter exiles the former as the
/// direct result of a champion ability. A third permanent watching another permanent’s
/// champion exile does not trigger, because no record distinguishes a champion exile from
/// another linked exile for a watcher outside the pair, and the exile’s `ExileLink` names the
/// championing source, not the watcher.
pub const CHAMPIONED: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("702.72c/championed");

fn default() -> logic::Definition {
    (put_into(EXILE) & this_way()).into()
}
