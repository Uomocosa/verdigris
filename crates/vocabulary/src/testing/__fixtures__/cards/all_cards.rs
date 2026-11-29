use crate::testing;

pub const REFERENCE_CARDS: &[testing::ReferenceCard] = &[
    testing::AZUSA_LOST_BUT_SEEKING,
    testing::BORDERLAND_MARAUDER,
    testing::CANCEL,
    testing::CARESS_OF_PHYREXIA,
    testing::CHUB_TOAD,
    testing::CRUCIBLE_OF_WORLDS,
    testing::DEMYSTIFY,
    testing::DISFIGURE,
    testing::DISPEL,
    testing::DIVINATION,
    testing::DOOM_BLADE,
    testing::ENDLESS_ONE,
    testing::ESSENCE_SCATTER,
    testing::FOREST,
    testing::GIANT_GROWTH,
    testing::GRIZZLY_BEARS,
    testing::GUT_SHOT,
    testing::ISAMARU_HOUND_OF_KONDA,
    testing::LABORATORY_MANIAC,
    testing::LEYLINE_OF_ANTICIPATION,
    testing::LEYLINE_OF_THE_VOID,
    testing::LIGHTNING_BOLT,
    testing::MIND_ROT,
    testing::MOUNTAIN,
    testing::MURDER,
    testing::NEGATE,
    testing::RAISE_THE_ALARM,
    testing::RELIQUARY_TOWER,
    testing::RULE_OF_LAW,
    testing::SCROLL_THIEF,
    testing::SIGN_IN_BLOOD,
    testing::SOUL_WARDEN,
    testing::SPORE_CRAWLER,
    testing::TOME_SCOUR,
    testing::TRAGIC_SLIP,
    testing::TUNDRA,
    testing::UPWELLING,
    testing::WALKING_CORPSE,
    testing::WATCHWOLF,
    testing::WAYLAY,
];

#[cfg(test)]
mod tests {
    use crate::testing;

    #[test]
    fn reference_cards_match_their_definitions() {
        assert!(!testing::REFERENCE_CARDS.is_empty());
        for card in testing::REFERENCE_CARDS {
            assert_eq!(
                ((card.definition)()).name.as_str(),
                card.name,
                "reference card {}",
                card.name
            );
        }
    }
}
