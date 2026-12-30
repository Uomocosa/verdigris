use crate::testing::prelude::*;

pub const KAHEERA_THE_ORPHANGUARD: Card = Card {
    name: TestCardName("Kaheera, the Orphanguard"),
    definition: || {
        card! {
            cards::creature(
                "Kaheera, the Orphanguard",
                cost![1]
                    .with_hybrid(magic_vocabulary::terms::Color::Green, magic_vocabulary::terms::Color::White)
                    .with_hybrid(magic_vocabulary::terms::Color::Green, magic_vocabulary::terms::Color::White),
                pt!(3, 2),
            )
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::CAT)
                .subtype(magic_vocabulary::BEAST);
            companion(
                count(
                    creature().in_zone(magic_vocabulary::LIBRARY.of(YOU))
                        & !(magic_vocabulary::card_text::filters::subtype(magic_vocabulary::CAT)
                            | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::ELEMENTAL)
                            | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::NIGHTMARE)
                            | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::DINOSAUR)
                            | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::BEAST)),
                )
                .is(magic_vocabulary::card_text::conditions::exactly(0)),
            ),
            vigilance(),
            all(
                another(creature())
                    & controlled_by(YOU)
                    & (magic_vocabulary::card_text::filters::subtype(magic_vocabulary::CAT)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::ELEMENTAL)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::NIGHTMARE)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::DINOSAUR)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::BEAST)),
            )
            .get(pt!(1, 1)),
            all(
                another(creature())
                    & controlled_by(YOU)
                    & (magic_vocabulary::card_text::filters::subtype(magic_vocabulary::CAT)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::ELEMENTAL)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::NIGHTMARE)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::DINOSAUR)
                        | magic_vocabulary::card_text::filters::subtype(magic_vocabulary::BEAST)),
            )
            .gain(vigilance()),
        }
    },
};
