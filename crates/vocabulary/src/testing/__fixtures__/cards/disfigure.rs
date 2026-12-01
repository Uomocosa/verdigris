use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature;
use crate::pt;
use crate::testing;

pub const DISFIGURE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Disfigure",
    definition: || {
        cards::instant("Disfigure", cost![B])
            .spell(card_text::target(1, creature()).get(pt!(-2, -2)))
    },
};
