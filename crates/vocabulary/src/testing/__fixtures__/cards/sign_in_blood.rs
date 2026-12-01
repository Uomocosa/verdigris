use crate::PLAYER;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::testing;

pub const SIGN_IN_BLOOD: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sign in Blood",
    definition: || {
        cards::sorcery("Sign in Blood", cost![B, B])
            .spell(card_text::target(1, PLAYER).do_(card_text::draw(2) & card_text::lose_life(2)))
    },
};
