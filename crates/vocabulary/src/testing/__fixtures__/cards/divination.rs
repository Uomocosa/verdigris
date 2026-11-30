use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const DIVINATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Divination",
    definition: || cards::sorcery("Divination", cost![2, U]).spell(effects::draw(2)),
};
