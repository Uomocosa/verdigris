use crate::prelude::*;

/// 702.164a Toxic is a static ability. It is written “toxic N,” where N is a number.
///
/// # Restates
///
/// 702.164b Some rules and effects refer to a creature’s “total toxic value.” A creature’s total
/// toxic value is the sum of all N values of toxic abilities that creature has.
///
/// 702.164c Combat damage dealt to a player by a creature with toxic causes that creature’s
/// controller to give the player a number of poison counters equal to that creature’s total toxic
/// value, in addition to the damage’s other results. See rule 120.3.
///
/// 120.3g Combat damage dealt to a player by a creature with toxic causes that creature’s
/// controller to give the player a number of poison counters equal to that creature’s total toxic
/// value, in addition to the damage’s other results. See rule 702.164, “Toxic.”
#[must_use]
pub fn toxic(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.164/toxic");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::KeywordAmount>().map_or_else(Vec::new, |n| {
        vec![
            THIS.whenever(deals_damage().provided(DEALS_COMBAT_DAMAGE & player().of(recipient())))
                .also(
                    POISON
                        .counters(terms::Amount::Fixed(u32::try_from(**n).unwrap_or_default()))
                        .on(recipient()),
                ),
        ]
    })
}
