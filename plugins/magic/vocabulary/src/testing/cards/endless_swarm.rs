use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const ENDLESS_SWARM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Endless Swarm",
    definition: || {
        card! {
            cards::sorcery("Endless Swarm", cost![5, G, G, G])
                .spell(create(
                    count(card() & in_zone(HAND.of(YOU))),
                    testing::tokens::SNAKE_TOKEN.definition
                ));
            keywords::epic(),
        }
    },
};
// no test_usage necessary
