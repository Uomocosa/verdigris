use crate::CREATURE;
use crate::THIS;
use crate::YOU;
use crate::card_text;
use crate::logic;
use crate::pt;
use crate::terms;

/// 702.108a Prowess is a triggered ability. “Prowess” means “Whenever you cast a noncreature
/// spell, this creature gets +1/+1 until end of turn.”
#[must_use]
pub fn prowess() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.108/prowess");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        card_text::whenever(
            YOU.cast(card_text::spell() & !card_text::card_type(CREATURE)),
            THIS.get(pt!(+1, +1)),
        )
        .into(),
    ]
}
