use crate::keywords;
use crate::prelude::*;
pub const BRAVE_THE_WILDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Brave the Wilds",
    definition: || {
        let target_land = target(1, land() & controlled_by(YOU)).only_if(keywords::was_bargained());
        let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
        let bargained = keywords::was_bargained();
        let becomes = target_land
            .clone()
            .apply(terms::Modification::Characteristic(
                terms::Layered::BecomeTypes {
                    types: vec![terms::CardType::Creature],
                    subtypes: vec![ELEMENTAL],
                    retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
                },
            ))
            .until_end_of_game()
            .if_(bargained.clone())
            .otherwise(nothing.clone());
        let base = target_land
            .clone()
            .apply(terms::Modification::Characteristic(
                terms::Layered::SetPowerToughness {
                    power: 3,
                    toughness: 3,
                },
            ))
            .until_end_of_game()
            .if_(bargained.clone())
            .otherwise(nothing.clone());
        let haste = target_land.gain(haste()).until_end_of_game().if_(bargained).otherwise(nothing);
        let search = YOU.search(
            1,
            LIBRARY.of(YOU),
            card_type(terms::CardType::Land) & supertype(terms::Supertype::Basic),
            HAND.of(YOU),
        );
        cards::sorcery("Brave the Wilds", cost![G])
            .keyword(keywords::bargain())
            .spell((becomes & base & haste & search & YOU.shuffle()).affected_by(YOU))
    },
};
// no test_usage necessary
