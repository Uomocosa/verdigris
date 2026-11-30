use crate::PLUS_ONE_PLUS_ONE;
use crate::card;
use crate::cards;
use crate::cost;
use crate::pt;
use crate::statics;
use crate::testing;

pub const SPIKE_FEEDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spike Feeder",
    definition: || {
        card! {
            cards::creature("Spike Feeder", cost![1, G, G], pt!(0, 0));
            statics::enters_with(2 * PLUS_ONE_PLUS_ONE),
        }
    },
};
