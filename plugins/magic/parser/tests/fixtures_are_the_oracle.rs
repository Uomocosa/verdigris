use magic_vocabulary::testing;
use verdigris_parser::OracleCard;

const GREEN: &[testing::ReferenceCard; 36] = &[
    testing::GRIZZLY_BEARS,
    testing::WALKING_CORPSE,
    testing::WATCHWOLF,
    testing::ISAMARU_HOUND_OF_KONDA,
    testing::FOREST,
    testing::MOUNTAIN,
    testing::TUNDRA,
    testing::LIGHTNING_BOLT,
    testing::MURDER,
    testing::DOOM_BLADE,
    testing::DEMYSTIFY,
    testing::CANCEL,
    testing::NEGATE,
    testing::ESSENCE_SCATTER,
    testing::DISPEL,
    testing::DIVINATION,
    testing::MIND_ROT,
    testing::TOME_SCOUR,
    testing::SIGN_IN_BLOOD,
    testing::DISFIGURE,
    testing::GIANT_GROWTH,
    testing::SPORE_CRAWLER,
    testing::SCROLL_THIEF,
    testing::GUT_SHOT,
    testing::RAISE_THE_ALARM,
    testing::BORDERLAND_MARAUDER,
    testing::SOUL_WARDEN,
    testing::CHUB_TOAD,
    testing::AZUSA_LOST_BUT_SEEKING,
    testing::CRUCIBLE_OF_WORLDS,
    testing::UPWELLING,
    testing::RELIQUARY_TOWER,
    testing::LEYLINE_OF_ANTICIPATION,
    testing::CARESS_OF_PHYREXIA,
    testing::PERILOUS_MYR,
    testing::GOBLIN_ARSONIST,
];

fn reference_by_name(name: &str) -> Option<testing::ReferenceCard> {
    testing::REFERENCE_CARDS.iter().find(|card| card.name == name).copied()
}

#[test]
fn green_cards_parse_equal_to_their_references() {
    let json = include_str!("data/oracle_fixture_cards.json");
    let cards = OracleCard::load_oracle_cards(json).expect("the fixture file loads");
    assert_eq!(cards.len(), 66);
    for wanted in GREEN {
        let card = cards
            .iter()
            .find(|card| card.name == wanted.name)
            .unwrap_or_else(|| panic!("fixture has {}", wanted.name));
        let definition =
            card.parse_card().unwrap_or_else(|error| panic!("{} parses: {error}", wanted.name));
        assert_eq!(definition, (wanted.definition)(), "{}", wanted.name);
    }
}

#[test]
fn oracle_coverage_report() {
    let json = include_str!("data/oracle_fixture_cards.json");
    let cards = OracleCard::load_oracle_cards(json).expect("the fixture file loads");
    for card in &cards {
        let green = GREEN.iter().any(|wanted| wanted.name == card.name);
        match card.parse_card() {
            Ok(definition) => {
                let marker = if green { "GREEN" } else { "red" };
                match reference_by_name(&card.name) {
                    Some(reference) if definition == (reference.definition)() => {
                        println!("{marker} equal: {}", card.name);
                    }
                    Some(_) => println!("{marker} DIFFERS: {}", card.name),
                    None => println!("{marker} parsed (no reference): {}", card.name),
                }
            }
            Err(error) => println!("red error: {}: {error}", card.name),
        }
    }
}
