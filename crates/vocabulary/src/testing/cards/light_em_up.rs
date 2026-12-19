use crate::keywords;
use crate::prelude::*;

pub const LIGHT_EM_UP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Light 'Em Up",
    definition: || {
        cards::instant("Light 'Em Up", cost![1, R]).keyword(keywords::casualty(2)).spell(
            THIS.deal(damage(2)).to(target(
                1,
                creature() | card_type(terms::CardType::Planeswalker),
            )),
        )
    },
};
// no test_usage necessary
