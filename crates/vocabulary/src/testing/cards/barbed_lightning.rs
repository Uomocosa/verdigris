use crate::keywords;
use crate::prelude::*;

pub const BARBED_LIGHTNING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Barbed Lightning",
    definition: || {
        cards::instant("Barbed Lightning", cost![2, R])
            .keyword(keywords::entwine(cost![2], Vec::new()))
            .spell(choose_one([
                THIS.deal(damage(3)).to(target(1, creature())),
                THIS.deal(damage(3)).to(target(
                    1,
                    player() | card_type(terms::CardType::Planeswalker),
                )),
            ]))
    },
};
// no test_usage necessary
