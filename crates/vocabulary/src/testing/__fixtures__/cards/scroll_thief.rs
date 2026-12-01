use crate::PLAYER;
use crate::THIS;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::pt;
use crate::rules;
use crate::testing;

pub const SCROLL_THIEF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Scroll Thief",
    definition: || {
        card! {
            cards::creature("Scroll Thief", cost![2, U], pt!(1, 3));
            card_text::whenever(
                THIS.deals(rules::COMBAT_DAMAGE).to(rules::a(PLAYER)),
                effects::draw(1),
            ),
        }
    },
};
