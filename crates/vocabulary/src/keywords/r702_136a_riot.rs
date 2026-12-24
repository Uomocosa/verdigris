use crate::prelude::*;

/// 702.136a Riot is a static ability. “Riot” means “You may have this permanent enter with an
/// additional +1/+1 counter on it. If you don’t, it gains haste.”
///
/// # Restates
///
/// 702.136b If a permanent has multiple instances of riot, each works separately.
///
/// # Notes
///
/// 614.12a/616.1e: the entering permanent's controller chooses before it enters; the counter is
/// taken with the move (614.1c, 122.6a) and declining writes the haste into the move's 400.7j
/// follow-up. 611.2e: "gains [an ability]" applies after the permanent is on the battlefield.
/// 702.136b: each instance asks once: equal instances on one permanent are counted per source
/// (`mtds/rules/replacement_source.rs`) and the applied set uses one copy per option
/// (`__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`).
/// The haste lasts indefinitely (Gatherer ruling, Gruul Spellbreaker 2019-01-25): it is created
/// with `UntilEndOfGame` and 400.7 ends it when the permanent changes zones.
#[must_use]
pub fn riot() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.136/riot");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        YOU.may_have(enters_with(1 * PLUS_ONE_PLUS_ONE)).otherwise(|entered| card_text::gain(
            haste()
        )
        .object_from(entered)
        .until_end_of_game()),
    ]
}
