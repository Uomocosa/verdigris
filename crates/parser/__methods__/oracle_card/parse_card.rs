use vocabulary::cards;

use crate::grammar;
use crate::parse_error::ParseError;
use crate::scryfall;

pub fn parse_card(card: &scryfall::OracleCard) -> Result<cards::CardDefinition, ParseError> {
    let cost = card.parsed_cost()?;
    let shell = card.card_shell(cost)?;
    let lines = card.text_lines();
    match lines.as_slice() {
        [] => Ok(shell),
        [line] if card.type_line.contains("Instant") || card.type_line.contains("Sorcery") => {
            match grammar::spell_line::SpellLine::from_card_line(&card.name, line).effect() {
                Ok(effect) => Ok(shell.spell(effect)),
                Err(stopped) => {
                    let text = card.oracle_text.as_deref().unwrap_or("");
                    Err(ParseError::Unparsed {
                        card: card.name.clone(),
                        line: line.clone(),
                        offset: text.find(line.as_str()).unwrap_or(0).saturating_add(stopped),
                    })
                }
            }
        }
        [line] if card.type_line.contains("Creature") => {
            match grammar::ability_line::AbilityLine::from_card_line(&card.name, line).abilities() {
                Ok(triggered) => {
                    Ok(triggered.into_iter().fold(shell, cards::CardDefinition::triggered))
                }
                Err(stopped) => {
                    let text = card.oracle_text.as_deref().unwrap_or("");
                    Err(ParseError::Unparsed {
                        card: card.name.clone(),
                        line: line.clone(),
                        offset: text.find(line.as_str()).unwrap_or(0).saturating_add(stopped),
                    })
                }
            }
        }
        [first, ..] => {
            let text = card.oracle_text.as_deref().unwrap_or("");
            Err(ParseError::Unparsed {
                card: card.name.clone(),
                line: first.clone(),
                offset: text.find(first.as_str()).unwrap_or(0),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use vocabulary::testing;

    use crate::parse_error::ParseError;
    use crate::scryfall;

    use super::parse_card;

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
        let definition = parse_card(&card).expect("bears parse");
        assert_eq!(definition, (testing::GRIZZLY_BEARS.definition)());
    }

    #[test]
    fn leftover_rules_text_is_an_unparsed_error() {
        let card = scryfall::OracleCard {
            name: String::from("Llanowar Elves"),
            mana_cost: Some(String::from("{G}")),
            type_line: String::from("Creature — Elf Druid"),
            oracle_text: Some(String::from("{T}: Add {G}.")),
            power: Some(String::from("1")),
            toughness: Some(String::from("1")),
        };
        let error = parse_card(&card).expect_err("rules text is not parsed yet");
        assert!(matches!(error, ParseError::Unparsed { .. }));
    }
}
