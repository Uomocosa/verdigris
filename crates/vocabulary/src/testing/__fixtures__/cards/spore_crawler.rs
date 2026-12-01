use crate::THIS;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::pt;
use crate::testing;

pub const SPORE_CRAWLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spore Crawler",
    definition: || {
        card! {
            cards::creature("Spore Crawler", cost![2, G], pt!(3, 2));
            card_text::when(THIS.dies(), effects::draw(1)),
        }
    },
};
