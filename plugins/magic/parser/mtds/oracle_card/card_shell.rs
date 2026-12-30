use magic_vocabulary::ANGEL;
use magic_vocabulary::AURA;
use magic_vocabulary::BEAR;
use magic_vocabulary::HUMAN;
use magic_vocabulary::MONK;
use magic_vocabulary::WIZARD;
use magic_vocabulary::card_text::cards;
use magic_vocabulary::logic;
use magic_vocabulary::prelude::{GOBLIN, MYR, SHAMAN};
use magic_vocabulary::terms;

use crate::ParseError;
use crate::scryfall;

const KNOWN_SUBTYPES: &[(&str, terms::SubtypeId)] = &[
    ("Angel", ANGEL),
    ("Bear", BEAR),
    ("Aura", AURA),
    ("Goblin", GOBLIN),
    ("Human", HUMAN),
    ("Monk", MONK),
    ("Myr", MYR),
    ("Shaman", SHAMAN),
    ("Wizard", WIZARD),
];

const LAND_WORDS: &[(&str, logic::LandType)] = &[
    ("Plains", logic::LandType::Plains),
    ("Island", logic::LandType::Island),
    ("Swamp", logic::LandType::Swamp),
    ("Mountain", logic::LandType::Mountain),
    ("Forest", logic::LandType::Forest),
];

pub fn card_shell(
    card: &scryfall::OracleCard,
    cost: logic::Mana,
) -> Result<logic::CardDefinition, ParseError> {
    let header = |field: &'static str, text: String| ParseError::Header {
        card: card.name.clone(),
        field,
        text,
    };
    let power_toughness = || -> Result<terms::PowerToughness, ParseError> {
        let power = card
            .power
            .as_deref()
            .unwrap_or("")
            .parse::<i32>()
            .map_err(|_| header("power", card.power.clone().unwrap_or_default()))?;
        let toughness = card
            .toughness
            .as_deref()
            .unwrap_or("")
            .parse::<i32>()
            .map_err(|_| header("toughness", card.toughness.clone().unwrap_or_default()))?;
        Ok(terms::PowerToughness { power, toughness })
    };
    let (before_dash, after_dash) = match card.type_line.split_once('—') {
        Some((before, after)) => (before, Some(after)),
        None => (card.type_line.as_str(), None),
    };
    let mut supertypes = Vec::new();
    let mut types = Vec::new();
    for word in before_dash.split_whitespace() {
        match word {
            "Basic" => supertypes.push(terms::Supertype::Basic),
            "Legendary" => supertypes.push(terms::Supertype::Legendary),
            "Snow" => supertypes.push(terms::Supertype::Snow),
            "World" => supertypes.push(terms::Supertype::World),
            "Ongoing" => supertypes.push(terms::Supertype::Ongoing),
            "Creature" => types.push(terms::CardType::Creature),
            "Instant" => types.push(terms::CardType::Instant),
            "Sorcery" => types.push(terms::CardType::Sorcery),
            "Land" => types.push(terms::CardType::Land),
            "Artifact" => types.push(terms::CardType::Artifact),
            "Enchantment" => types.push(terms::CardType::Enchantment),
            "Planeswalker" => types.push(terms::CardType::Planeswalker),
            _ => return Err(header("type_line", card.type_line.clone())),
        }
    }
    let mut land_types = Vec::new();
    let mut subtype_ids = Vec::new();
    if let Some(after) = after_dash {
        for word in after.split_whitespace() {
            match LAND_WORDS.iter().find(|&(known, _)| *known == word) {
                Some(&(_, land)) => land_types.push(land),
                None => {
                    if let Some(&(_, id)) = KNOWN_SUBTYPES.iter().find(|&(known, _)| *known == word)
                    {
                        subtype_ids.push(id);
                    }
                }
            }
        }
    }
    let mut definition = if types == [terms::CardType::Creature] {
        cards::creature(card.name.clone(), cost, power_toughness()?)
    } else if types == [terms::CardType::Artifact, terms::CardType::Creature] {
        cards::artifact_creature(card.name.clone(), cost, power_toughness()?)
    } else if types == [terms::CardType::Instant] {
        cards::instant(card.name.clone(), cost)
    } else if types == [terms::CardType::Sorcery] {
        cards::sorcery(card.name.clone(), cost)
    } else if types == [terms::CardType::Land] {
        cards::land(card.name.clone(), land_types)
    } else if types == [terms::CardType::Artifact] {
        logic::CardDefinition::from_artifact(card.name.clone(), cost)
    } else if types == [terms::CardType::Enchantment] {
        logic::CardDefinition::from_enchantment(card.name.clone(), cost)
    } else {
        return Err(header("type_line", card.type_line.clone()));
    };
    for supertype in supertypes {
        definition = definition.supertype(supertype);
    }
    for subtype in subtype_ids {
        definition = definition.subtype(subtype);
    }
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use crate::scryfall;
    use magic_vocabulary::cost;
    use magic_vocabulary::testing;

    use super::card_shell;

    #[test]
    fn test_usage() {
        let card = scryfall::OracleCard {
            name: String::from("Grizzly Bears"),
            mana_cost: Some(String::from("{1}{G}")),
            type_line: String::from("Creature — Bear"),
            oracle_text: None,
            power: Some(String::from("2")),
            toughness: Some(String::from("2")),
        };
        let shell = card_shell(&card, cost![1, G]).expect("bears shell parses");
        assert_eq!(shell, (testing::GRIZZLY_BEARS.definition)());
    }

    #[test]
    fn legendary_and_lands_match_their_references() {
        let isamaru = scryfall::OracleCard {
            name: String::from("Isamaru, Hound of Konda"),
            mana_cost: Some(String::from("{W}")),
            type_line: String::from("Legendary Creature — Dog"),
            oracle_text: None,
            power: Some(String::from("2")),
            toughness: Some(String::from("2")),
        };
        let shell = card_shell(&isamaru, cost![W]).expect("isamaru shell parses");
        assert_eq!(shell, (testing::ISAMARU_HOUND_OF_KONDA.definition)());
        let forest = scryfall::OracleCard {
            name: String::from("Forest"),
            mana_cost: None,
            type_line: String::from("Basic Land — Forest"),
            oracle_text: Some(String::from("({T}: Add {G}.)")),
            power: None,
            toughness: None,
        };
        let shell = card_shell(&forest, cost![]).expect("forest shell parses");
        assert_eq!(shell, (testing::FOREST.definition)());
        let tundra = scryfall::OracleCard {
            name: String::from("Tundra"),
            mana_cost: None,
            type_line: String::from("Land — Plains Island"),
            oracle_text: Some(String::from("({T}: Add {W} or {U}.)")),
            power: None,
            toughness: None,
        };
        let shell = card_shell(&tundra, cost![]).expect("tundra shell parses");
        assert_eq!(shell, (testing::TUNDRA.definition)());
    }
}
