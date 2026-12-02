use crate::DAMAGE_MARKED;
use crate::LOSES_LIFE;
use crate::MINUS_ONE_MINUS_ONE;
use crate::POISON;
use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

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
pub fn r702_90b_infect() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.90/infect");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.instead_of(LOSES_LIFE)
            .puts(POISON.counters(card_text::damage_amount()).on(card_text::recipient())),
        THIS.instead_of(DAMAGE_MARKED).puts(
            MINUS_ONE_MINUS_ONE.counters(card_text::damage_amount()).on(card_text::recipient()),
        ),
    ]
}
