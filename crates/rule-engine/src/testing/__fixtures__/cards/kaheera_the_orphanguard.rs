use crate::testing::prelude::*;

pub const KAHEERA_THE_ORPHANGUARD: Card = Card {
    name: TestCardName("Kaheera, the Orphanguard"),
    definition: || {
        card! {
            cards::creature(
                "Kaheera, the Orphanguard",
                cost![1]
                    .with_hybrid(vocabulary::terms::Color::Green, vocabulary::terms::Color::White)
                    .with_hybrid(vocabulary::terms::Color::Green, vocabulary::terms::Color::White),
                pt!(3, 2),
            )
                .supertype(cards::Supertype::Legendary)
                .subtype(vocabulary::CAT)
                .subtype(vocabulary::BEAST);
            companion(
                count(
                    creature()
                        & !(vocabulary::card_text::filters::subtype(vocabulary::CAT)
                            | vocabulary::card_text::filters::subtype(vocabulary::ELEMENTAL)
                            | vocabulary::card_text::filters::subtype(vocabulary::NIGHTMARE)
                            | vocabulary::card_text::filters::subtype(vocabulary::DINOSAUR)
                            | vocabulary::card_text::filters::subtype(vocabulary::BEAST))
                        & vocabulary::card_text::conditions::in_zone(vocabulary::LIBRARY.of(YOU)),
                )
                .is(vocabulary::card_text::conditions::exactly(0)),
            ),
            vigilance(),
            all(
                another_creature()
                    & controlled_by(YOU)
                    & (vocabulary::card_text::filters::subtype(vocabulary::CAT)
                        | vocabulary::card_text::filters::subtype(vocabulary::ELEMENTAL)
                        | vocabulary::card_text::filters::subtype(vocabulary::NIGHTMARE)
                        | vocabulary::card_text::filters::subtype(vocabulary::DINOSAUR)
                        | vocabulary::card_text::filters::subtype(vocabulary::BEAST)),
            )
            .get_pt(1, 1),
            all(
                another_creature()
                    & controlled_by(YOU)
                    & (vocabulary::card_text::filters::subtype(vocabulary::CAT)
                        | vocabulary::card_text::filters::subtype(vocabulary::ELEMENTAL)
                        | vocabulary::card_text::filters::subtype(vocabulary::NIGHTMARE)
                        | vocabulary::card_text::filters::subtype(vocabulary::DINOSAUR)
                        | vocabulary::card_text::filters::subtype(vocabulary::BEAST)),
            )
            .gain(vigilance()),
        }
    },
};
