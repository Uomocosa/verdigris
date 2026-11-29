use crate::cards;
use crate::cost;
use crate::creature;
use crate::effects;
use crate::pt;
use crate::testing;

pub const DISFIGURE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Disfigure",
    definition: || {
        cards::instant("Disfigure", cost![B]).spell(effects::target(1, creature()).get(pt!(-2, -2)))
    },
};
