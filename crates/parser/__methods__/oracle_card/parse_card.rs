use vocabulary::abilities;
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
                Err(_) => {
                    match grammar::static_line::StaticLine::from_card_line(&card.name, line)
                        .ability()
                    {
                        Ok(ability) => Ok(shell.abilities([ability])),
                        Err(stopped) => {
                            let text = card.oracle_text.as_deref().unwrap_or("");
                            Err(ParseError::Unparsed {
                                card: card.name.clone(),
                                line: line.clone(),
                                offset: text
                                    .find(line.as_str())
                                    .unwrap_or(0)
                                    .saturating_add(stopped),
                            })
                        }
                    }
                }
            }
        }
        [line] => {
            match grammar::static_line::StaticLine::from_card_line(&card.name, line).ability() {
                Ok(ability) => Ok(shell.abilities([ability])),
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
        [_, _, ..] => {
            let text = card.oracle_text.as_deref().unwrap_or("");
            let mut parsed = Vec::new();
            for line in &lines {
                match grammar::static_line::StaticLine::from_card_line(&card.name, line).ability() {
                    Ok(ability) => parsed.push(ability),
                    Err(stopped) => {
                        return Err(ParseError::Unparsed {
                            card: card.name.clone(),
                            line: line.clone(),
                            offset: text.find(line.as_str()).unwrap_or(0).saturating_add(stopped),
                        });
                    }
                }
            }
            parsed.sort_by_key(|ability| !matches!(ability, abilities::Ability::Activated(_)));
            let mut definition = shell;
            for ability in parsed {
                definition.text.push(ability);
            }
            Ok(definition)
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
            name: String::from("Child of Night"),
            mana_cost: Some(String::from("{1}{B}")),
            type_line: String::from("Creature — Vampire"),
            oracle_text: Some(String::from("Lifelink")),
            power: Some(String::from("2")),
            toughness: Some(String::from("1")),
        };
        let error = parse_card(&card).expect_err("keyword text is not parsed yet");
        assert!(matches!(error, ParseError::Unparsed { .. }));
    }
}
