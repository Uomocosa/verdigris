use crate::prelude::*;
pub const CARESS_OF_PHYREXIA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Caress of Phyrexia",
    definition: || {
        cards::sorcery("Caress of Phyrexia", cost![3, B, B]).spell(
            card_text::target(1, PLAYER)
                .do_(card_text::draw(3) & card_text::lose_life(3) & card_text::get(3 * POISON)),
        )
    },
};
