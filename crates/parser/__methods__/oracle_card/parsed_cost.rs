use vocabulary::cards;
use winnow::Parser;
use winnow::combinator::delimited;
use winnow::combinator::repeat;
use winnow::error::ContextError;
use winnow::token::take_till;

use crate::ParseError;
use crate::scryfall;

pub fn parsed_cost(card: &scryfall::OracleCard) -> Result<cards::Cost, ParseError> {
    let text = card.mana_cost.as_deref().unwrap_or("");
    let mut input = text;
    let symbols: Vec<&str> = repeat(
        0..,
        delimited('{', take_till::<char, &str, ContextError>(0.., '}'), '}'),
    )
    .parse_next(&mut input)
    .map_err(|_| ParseError::Header {
        card: card.name.clone(),
        field: "mana_cost",
        text: text.to_owned(),
    })?;
    if !input.is_empty() {
        return Err(ParseError::Header {
            card: card.name.clone(),
            field: "mana_cost",
            text: text.to_owned(),
        });
    }
    let mut cost = cards::Cost::default();
    for symbol in symbols {
        cost = match symbol {
            "W" => cost.plus(cards::ManaSymbol::White),
            "U" => cost.plus(cards::ManaSymbol::Blue),
            "B" => cost.plus(cards::ManaSymbol::Black),
            "R" => cost.plus(cards::ManaSymbol::Red),
            "G" => cost.plus(cards::ManaSymbol::Green),
            "C" => cost.plus(cards::ManaSymbol::Colorless),
            "X" => cost.with_variable(),
            "W/P" => cost.with_phyrexian(cards::Color::White),
            "U/P" => cost.with_phyrexian(cards::Color::Blue),
            "B/P" => cost.with_phyrexian(cards::Color::Black),
            "R/P" => cost.with_phyrexian(cards::Color::Red),
            "G/P" => cost.with_phyrexian(cards::Color::Green),
            digits => match digits.parse::<u32>() {
                Ok(amount) => cost.plus(cards::ManaSymbol::Generic(amount)),
                Err(_) => {
                    return Err(ParseError::Header {
                        card: card.name.clone(),
                        field: "mana_cost",
                        text: text.to_owned(),
                    });
                }
            },
        };
    }
    Ok(cost)
}

#[cfg(test)]
mod tests {
    use vocabulary::cards;
    use vocabulary::cost;

    use crate::scryfall;

    use super::parsed_cost;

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
        assert_eq!(parsed_cost(&card).expect("bears cost parses"), cost![1, G]);
        assert_eq!(
            cards::Cost::default().plus(cards::ManaSymbol::Green).green,
            1
        );
    }

    #[test]
    fn empty_cost_is_free_and_variable_counts() {
        let free = scryfall::OracleCard {
            name: String::from("Forest"),
            mana_cost: None,
            type_line: String::from("Basic Land — Forest"),
            oracle_text: Some(String::from("({T}: Add {G}.)")),
            power: None,
            toughness: None,
        };
        assert_eq!(
            parsed_cost(&free).expect("empty cost parses"),
            cards::Cost::default()
        );
        let variable = scryfall::OracleCard {
            name: String::from("Endless One"),
            mana_cost: Some(String::from("{X}")),
            type_line: String::from("Creature — Eldrazi"),
            oracle_text: Some(String::from(
                "Endless One enters with X +1/+1 counters on it.",
            )),
            power: Some(String::from("0")),
            toughness: Some(String::from("0")),
        };
        assert_eq!(
            parsed_cost(&variable).expect("variable cost parses"),
            cost![X]
        );
    }

    #[test]
    fn unknown_symbol_is_a_header_error() {
        let card = scryfall::OracleCard {
            name: String::from("Mystery"),
            mana_cost: Some(String::from("{Q}")),
            type_line: String::from("Creature — Spirit"),
            oracle_text: None,
            power: Some(String::from("1")),
            toughness: Some(String::from("1")),
        };
        assert!(parsed_cost(&card).is_err());
    }

    #[test]
    fn phyrexian_mana_matches_its_reference_builder() {
        let card = scryfall::OracleCard {
            name: String::from("Gut Shot"),
            mana_cost: Some(String::from("{R/P}")),
            type_line: String::from("Instant"),
            oracle_text: Some(String::from(
                "({R/P} can be paid with either {R} or 2 life.)\nGut Shot deals 1 damage to any target.",
            )),
            power: None,
            toughness: None,
        };
        assert_eq!(
            parsed_cost(&card).expect("phyrexian cost parses"),
            cards::Cost::default().with_phyrexian(cards::Color::Red)
        );
    }
}
