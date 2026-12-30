use crate::testing::prelude::*;

pub const RHOX_FAITHMENDER: Card = Card {
    name: TestCardName("Rhox Faithmender"),
    definition: || {
        card! {
            cards::creature("Rhox Faithmender", cost![3, W], pt!(1, 5));
            lifelink(),
            if_you().would(GAIN_LIFE)
                .instead(
                    gain_life(
                        magic_vocabulary::terms::KeywordAmount(2)
                            * magic_vocabulary::terms::Amount::FromArg(GainLife::AMOUNT),
                    )
                    .affected_by(GainLife::PLAYER),
                ),
        }
    },
};
