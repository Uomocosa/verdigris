use crate::keywords;
use crate::prelude::*;
pub const BRAVE_THE_WILDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Brave the Wilds",
    definition: || {
        let land = || target(1, land() & controlled_by(YOU)).only_if(keywords::was_bargained());
        let bargained = (land().becomes(ELEMENTAL & CREATURE).until_end_of_game()
            & land().base_pt(pt!(3, 3)).until_end_of_game()
            & land().gain(haste()).until_end_of_game())
        .if_(keywords::was_bargained());
        let search = YOU
            .search(LIBRARY.of(YOU))
            .for_(one(card_type(LAND) & supertype(terms::Supertype::Basic)))
            .then(|found| put(found).into(HAND.of(YOU)).into());
        cards::sorcery("Brave the Wilds", cost![G])
            .keyword(keywords::bargain())
            .spell((bargained & search & YOU.shuffle()).affected_by(YOU))
    },
};
// no test_usage necessary
