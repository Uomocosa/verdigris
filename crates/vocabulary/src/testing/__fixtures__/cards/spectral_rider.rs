use crate::prelude::*;
pub const SPECTRAL_RIDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spectral Rider",
    definition: || {
        card! {
            cards::creature("Spectral Rider", cost![W, W], pt!(2, 2));
            card_text::intimidate(),
        }
    },
};
