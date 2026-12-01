use crate::PLAYER;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const MIND_ROT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mind Rot",
    definition: || {
        cards::sorcery("Mind Rot", cost![2, B]).spell(card_text::target(1, PLAYER).discard(2))
    },
};
