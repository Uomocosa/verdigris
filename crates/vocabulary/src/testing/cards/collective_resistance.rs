use crate::keywords;
use crate::prelude::*;

pub const COLLECTIVE_RESISTANCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Collective Resistance",
    definition: || {
        let victim = target(1, creature());
        cards::instant("Collective Resistance", cost![1, G])
            .keyword(keywords::escalate(cost![G], Vec::new()))
            .spell(choose_one_or_more([
                destroy(target(1, artifact())),
                destroy(target(1, enchantment())),
                victim.clone().gain(hexproof()).until_end_of_turn()
                    & victim.gain(indestructible()).until_end_of_turn(),
            ]))
    },
};
// no test_usage necessary
