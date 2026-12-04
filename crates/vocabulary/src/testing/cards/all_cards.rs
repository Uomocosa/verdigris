use crate::prelude::*;
pub const REFERENCE_CARDS: &[testing::ReferenceCard] = &[
    testing::AJANIS_PRIDEMATE,
    testing::AZUSA_LOST_BUT_SEEKING,
    testing::BATTLEGROWTH,
    testing::BLESSED_WIND,
    testing::BILIOUS_SKULLDWELLER,
    testing::BORDERLAND_MARAUDER,
    testing::CANCEL,
    testing::CARESS_OF_PHYREXIA,
    testing::CHUB_TOAD,
    testing::CRUCIBLE_OF_WORLDS,
    testing::DEVOTED_RETAINER,
    testing::DEMYSTIFY,
    testing::DIABOLIC_EDICT,
    testing::DISFIGURE,
    testing::DISPEL,
    testing::DIVINATION,
    testing::DOOM_BLADE,
    testing::ENCHANTRESS_PRESENCE,
    testing::ENDLESS_ONE,
    testing::ESSENCE_SCATTER,
    testing::AKRASAN_SQUIRE,
    testing::BOG_WRAITH,
    testing::FOREST,
    testing::GIANT_GROWTH,
    testing::GOBLIN_ARSONIST,
    testing::GRIZZLY_BEARS,
    testing::GUT_SHOT,
    testing::HATEFLAYER,
    testing::HIGH_GROUND,
    testing::ISAMARU_HOUND_OF_KONDA,
    testing::KHENRA_ETERNAL,
    testing::LABORATORY_MANIAC,
    testing::LEYLINE_OF_ANTICIPATION,
    testing::LEYLINE_OF_THE_VOID,
    testing::LIGHTNING_BOLT,
    testing::LLANOWAR_ELVES,
    testing::MIND_ROT,
    testing::MOGG_FLUNKIES,
    testing::MOUNTAIN,
    testing::MTENDA_HERDER,
    testing::MURDER,
    testing::MURK_DWELLERS,
    testing::NEGATE,
    testing::PERILOUS_MYR,
    testing::RAISE_THE_ALARM,
    testing::RAZORTOOTH_RATS,
    testing::REGENERATE,
    testing::RELIQUARY_TOWER,
    testing::RIGHTEOUS_CAUSE,
    testing::ROGUE_KAVU,
    testing::RULE_OF_LAW,
    testing::SCROLL_THIEF,
    testing::SEA_KINGS_BLESSING,
    testing::SIGN_IN_BLOOD,
    testing::SOUL_WARDEN,
    testing::MONASTERY_SWIFTSPEAR,
    testing::SPECTRAL_RIDER,
    testing::SWAMP,
    testing::SPIKE_FEEDER,
    testing::SPIRIT_OF_THE_LABYRINTH,
    testing::SPORE_CRAWLER,
    testing::THOUGHT_REFLECTION,
    testing::TIME_WARP,
    testing::TOME_SCOUR,
    testing::TRAGIC_SLIP,
    testing::TUNDRA,
    testing::ULAMOGS_CRUSHER,
    testing::UNLEASH_FURY,
    testing::UPWELLING,
    testing::WALKING_CORPSE,
    testing::WATCHWOLF,
    testing::WAYLAY,
    testing::WEI_ELITE_COMPANIONS,
];

#[cfg(test)]
mod tests {
    use crate::testing;

    #[test]
    fn test_usage() {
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
