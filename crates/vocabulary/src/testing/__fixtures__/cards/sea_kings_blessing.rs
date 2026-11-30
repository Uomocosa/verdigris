use crate::cards;
use crate::cost;
use crate::creature;
use crate::effects;
use crate::testing;

pub const SEA_KINGS_BLESSING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sea Kings' Blessing",
    definition: || {
        cards::instant("Sea Kings' Blessing", cost![U])
            .spell(effects::target(1, creature()).become_color(cards::Color::Blue))
    },
};
