use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature;
use crate::pt;
use crate::testing;

pub const GIANT_GROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Giant Growth",
    definition: || {
        cards::instant("Giant Growth", cost![G])
            .spell(card_text::target(1, creature()).get(pt!(3, 3)))
    },
};
