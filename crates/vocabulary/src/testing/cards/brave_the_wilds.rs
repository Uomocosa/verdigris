use crate::keywords;
use crate::prelude::*;
pub const BRAVE_THE_WILDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Brave the Wilds",
    definition: || {
        let target_land = target(1, land() & controlled_by(YOU)).only_if(keywords::was_bargained());
        let bargained = keywords::was_bargained();
        let becomes = target_land
            .clone()
            .becomes(ELEMENTAL & CREATURE)
            .until_end_of_game()
            .if_(bargained.clone());
        let base =
            target_land.clone().base_pt(pt!(3, 3)).until_end_of_game().if_(bargained.clone());
        let haste = target_land.gain(haste()).until_end_of_game().if_(bargained);
        let search = YOU
            .search(LIBRARY.of(YOU))
            .for_(one(card_type(LAND) & supertype(terms::Supertype::Basic)))
            .then(|found| put(found).into(HAND.of(YOU)));
        cards::sorcery("Brave the Wilds", cost![G])
            .keyword(keywords::bargain())
            .spell((becomes & base & haste & search & YOU.shuffle()).affected_by(YOU))
    },
};
// no test_usage necessary
