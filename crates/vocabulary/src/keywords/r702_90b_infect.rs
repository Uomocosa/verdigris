use crate::prelude::*;

/// 702.90b
///
/// Damage dealt to a player by a source with infect doesn’t cause that player to lose life. Rather,
/// it causes that source’s controller to give the player that many poison counters. See rule 120.3.
///
/// # Restates
///
/// 120.3b
///
/// Damage dealt to a player by a source with infect causes that source’s controller to give the
/// player that many poison counters.
///
/// 120.3d
///
/// Damage dealt to a creature by a source with wither and/or infect causes that source’s controller
/// to put that many -1/-1 counters on that creature.
#[must_use]
pub fn infect() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.90/infect");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.instead_of(LOSES_LIFE).put(put_counters(damage_amount() * POISON).on(recipient())),
        THIS.instead_of(DAMAGE_MARKED)
            .put(put_counters(damage_amount() * MINUS_ONE_MINUS_ONE).on(recipient())),
    ]
}
