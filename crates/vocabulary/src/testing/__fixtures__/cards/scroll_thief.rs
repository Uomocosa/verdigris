use crate::prelude::*;
pub const SCROLL_THIEF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Scroll Thief",
    definition: || {
        card! {
            cards::creature("Scroll Thief", cost![2, U], pt!(1, 3));
            card_text::whenever(
                THIS.deals(terms::COMBAT_DAMAGE).to(card_text::a(PLAYER)),
                card_text::draw(1),
            ),
        }
    },
};
