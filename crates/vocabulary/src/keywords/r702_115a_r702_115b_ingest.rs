use crate::prelude::*;

/// 702.115a Ingest is a triggered ability. “Ingest” means “Whenever this creature deals combat
/// damage to a player, that player exiles the top card of their library.”
///
/// 702.115b If a creature has multiple instances of ingest, each triggers separately.
#[must_use]
pub fn ingest() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.115/ingest");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
        |dealt| dealt.recipient().do_(exile(top_card_of(LIBRARY.of(dealt.recipient())))),
    )]
}
