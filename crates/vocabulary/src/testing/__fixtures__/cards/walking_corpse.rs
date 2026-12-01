use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const WALKING_CORPSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Walking Corpse",
    definition: || cards::creature("Walking Corpse", cost![1, B], pt!(2, 2)),
};
