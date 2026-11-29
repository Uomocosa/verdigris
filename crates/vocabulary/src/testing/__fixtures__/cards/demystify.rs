use crate::cards;
use crate::cost;
use crate::effects;
use crate::enchantment;
use crate::testing;

pub const DEMYSTIFY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Demystify",
    definition: || {
        cards::instant("Demystify", cost![W])
            .spell(effects::destroy(effects::target(1, enchantment())))
    },
};
