use crate::prelude::*;

pub const ALIVE_WELL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Alive",
    definition: || {
        cards::split(
            card! {
                cards::sorcery("Alive", cost![3, G])
                    .spell(creates(1, testing::tokens::CENTAUR_TOKEN.definition));
                fuse(),
            },
            card! {
                cards::sorcery("Well", cost![W]).spell(YOU.do_(gain_life(
                    terms::KeywordAmount(2)
                        * terms::Amount::Count(Box::new(creature() & controlled_by(YOU))),
                )));
                fuse(),
            },
        )
    },
};
// no test_usage necessary
