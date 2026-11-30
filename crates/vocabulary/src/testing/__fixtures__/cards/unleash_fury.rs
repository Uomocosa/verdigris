use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const UNLEASH_FURY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Unleash Fury",
    definition: || {
        cards::instant("Unleash Fury", cost![1, R]).spell(effects::double_power(effects::target(
            1,
            effects::creature(),
        )))
    },
};
