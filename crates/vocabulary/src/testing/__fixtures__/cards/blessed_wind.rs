use crate::cards;
use crate::cost;
use crate::effects;
use crate::rules;
use crate::testing;

pub const BLESSED_WIND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Blessed Wind",
    definition: || {
        cards::sorcery("Blessed Wind", cost![7, W, W])
            .spell(effects::target(1, rules::PLAYER).do_(effects::set_life_total(20)))
    },
};
