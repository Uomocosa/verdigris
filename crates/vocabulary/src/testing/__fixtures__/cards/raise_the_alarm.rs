use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const SOLDIER_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Soldier",
    definition: || cards::creature("Soldier", cost![W], pt!(1, 1)),
};

pub const RAISE_THE_ALARM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Raise the Alarm",
    definition: || {
        cards::instant("Raise the Alarm", cost![1, W])
            .spell(card_text::creates(2, SOLDIER_TOKEN.definition.into()))
    },
};
