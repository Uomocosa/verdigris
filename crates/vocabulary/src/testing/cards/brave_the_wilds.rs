use crate::keywords;
use crate::prelude::*;
pub const BRAVE_THE_WILDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Brave the Wilds",
    definition: || {
        let land = target(1, land() & controlled_by(YOU)).only_if(keywords::was_bargained());
        let bargained = (land.clone().becomes(ELEMENTAL & CREATURE).for_the_rest_of_the_game()
            & land.clone().base_pt(pt!(3, 3)).for_the_rest_of_the_game()
            & land.gain(haste()).for_the_rest_of_the_game())
        .if_(keywords::was_bargained());
        let search = search(LIBRARY.of(YOU))
            .for_(one(card_type(LAND) & supertype(terms::Supertype::Basic)))
            .then(|found| put(found).into(HAND.of(YOU)));
        cards::sorcery("Brave the Wilds", cost![G])
            .keyword(keywords::bargain())
            .spell((bargained & search & shuffle(LIBRARY.of(YOU))).affected_by(YOU))
    },
};
// no test_usage necessary
