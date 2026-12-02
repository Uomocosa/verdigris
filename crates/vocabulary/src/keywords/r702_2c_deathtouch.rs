use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.2c
///
/// Any nonzero amount of combat damage assigned to a creature by a source with deathtouch is
/// considered to be lethal damage for the purposes of determining if a proposed combat damage
/// assignment is valid, regardless of that creature’s toughness. See rules 510.1c–d.
#[must_use]
pub fn r702_2c_deathtouch() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.2/deathtouch");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.counts_as(terms::LETHAL_DAMAGE)
            .when(card_text::assigning_combat_damage().greater_than(0)),
    ]
}
