use magic_vocabulary::logic;
use magic_vocabulary::terms;
use winnow::Parser;
use winnow::combinator::delimited;
use winnow::combinator::repeat;
use winnow::error::ContextError;
use winnow::token::take_till;

use crate::ParseError;
use crate::scryfall;

pub fn parsed_cost(card: &scryfall::OracleCard) -> Result<logic::Mana, ParseError> {
    let text = card.mana_cost.as_deref().unwrap_or("");
    let header = || ParseError::Header {
        card: card.name.clone(),
        field: "mana_cost",
        text: text.to_owned(),
    };
    let unsupported = |_error: terms::UnsupportedManaSymbol| header();
    let mut input = text;
    let symbols: Vec<&str> = repeat(
        0..,
        delimited('{', take_till::<char, &str, ContextError>(0.., '}'), '}'),
    )
    .parse_next(&mut input)
    .map_err(|_| header())?;
    if !input.is_empty() {
        return Err(header());
    }
    let mut cost = logic::Mana::default();
    for symbol in symbols {
        cost = match symbol {
            "W" => cost.plus(terms::ManaSymbol::White).map_err(unsupported)?,
            "U" => cost.plus(terms::ManaSymbol::Blue).map_err(unsupported)?,
            "B" => cost.plus(terms::ManaSymbol::Black).map_err(unsupported)?,
            "R" => cost.plus(terms::ManaSymbol::Red).map_err(unsupported)?,
            "G" => cost.plus(terms::ManaSymbol::Green).map_err(unsupported)?,
            "C" => cost.plus(terms::ManaSymbol::Colorless).map_err(unsupported)?,
            "X" => cost.with_variable(),
            "W/P" => cost.with_phyrexian(terms::Color::White),
            "U/P" => cost.with_phyrexian(terms::Color::Blue),
            "B/P" => cost.with_phyrexian(terms::Color::Black),
            "R/P" => cost.with_phyrexian(terms::Color::Red),
            "G/P" => cost.with_phyrexian(terms::Color::Green),
            "W/U" => cost.with_hybrid(terms::Color::White, terms::Color::Blue),
            "W/B" => cost.with_hybrid(terms::Color::White, terms::Color::Black),
            "W/R" => cost.with_hybrid(terms::Color::White, terms::Color::Red),
            "W/G" => cost.with_hybrid(terms::Color::White, terms::Color::Green),
            "U/B" => cost.with_hybrid(terms::Color::Blue, terms::Color::Black),
            "U/R" => cost.with_hybrid(terms::Color::Blue, terms::Color::Red),
            "U/G" => cost.with_hybrid(terms::Color::Blue, terms::Color::Green),
            "B/R" => cost.with_hybrid(terms::Color::Black, terms::Color::Red),
            "B/G" => cost.with_hybrid(terms::Color::Black, terms::Color::Green),
            "R/G" => cost.with_hybrid(terms::Color::Red, terms::Color::Green),
            "G/W" => cost.with_hybrid(terms::Color::Green, terms::Color::White),
            "G/U" => cost.with_hybrid(terms::Color::Green, terms::Color::Blue),
            "B/U" => cost.with_hybrid(terms::Color::Black, terms::Color::Blue),
            "B/W" => cost.with_hybrid(terms::Color::Black, terms::Color::White),
            "R/U" => cost.with_hybrid(terms::Color::Red, terms::Color::Blue),
            "R/W" => cost.with_hybrid(terms::Color::Red, terms::Color::White),
            "R/B" => cost.with_hybrid(terms::Color::Red, terms::Color::Black),
            "G/B" => cost.with_hybrid(terms::Color::Green, terms::Color::Black),
            "G/R" => cost.with_hybrid(terms::Color::Green, terms::Color::Red),
            "U/W" => cost.with_hybrid(terms::Color::Blue, terms::Color::White),
            "W/U/P" => cost.with_phyrexian_hybrid(terms::Color::White, terms::Color::Blue),
            "W/B/P" => cost.with_phyrexian_hybrid(terms::Color::White, terms::Color::Black),
            "W/R/P" => cost.with_phyrexian_hybrid(terms::Color::White, terms::Color::Red),
            "W/G/P" => cost.with_phyrexian_hybrid(terms::Color::White, terms::Color::Green),
            "U/B/P" => cost.with_phyrexian_hybrid(terms::Color::Blue, terms::Color::Black),
            "U/R/P" => cost.with_phyrexian_hybrid(terms::Color::Blue, terms::Color::Red),
            "U/G/P" => cost.with_phyrexian_hybrid(terms::Color::Blue, terms::Color::Green),
            "B/R/P" => cost.with_phyrexian_hybrid(terms::Color::Black, terms::Color::Red),
            "B/G/P" => cost.with_phyrexian_hybrid(terms::Color::Black, terms::Color::Green),
            "R/G/P" => cost.with_phyrexian_hybrid(terms::Color::Red, terms::Color::Green),
            "G/U/P" => cost.with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue),
            "G/W/P" => cost.with_phyrexian_hybrid(terms::Color::Green, terms::Color::White),
            "B/U/P" => cost.with_phyrexian_hybrid(terms::Color::Black, terms::Color::Blue),
            "B/W/P" => cost.with_phyrexian_hybrid(terms::Color::Black, terms::Color::White),
            "R/U/P" => cost.with_phyrexian_hybrid(terms::Color::Red, terms::Color::Blue),
            "R/W/P" => cost.with_phyrexian_hybrid(terms::Color::Red, terms::Color::White),
            "R/B/P" => cost.with_phyrexian_hybrid(terms::Color::Red, terms::Color::Black),
            "G/B/P" => cost.with_phyrexian_hybrid(terms::Color::Green, terms::Color::Black),
            "G/R/P" => cost.with_phyrexian_hybrid(terms::Color::Green, terms::Color::Red),
            "U/W/P" => cost.with_phyrexian_hybrid(terms::Color::Blue, terms::Color::White),
            digits => match digits.parse::<u32>() {
                Ok(amount) => cost.plus(terms::ManaSymbol::Generic(amount)).map_err(unsupported)?,
                Err(_) => return Err(header()),
            },
        };
    }
    Ok(cost)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic;
    use magic_vocabulary::terms;

    use crate::scryfall;
    use magic_vocabulary::cost;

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
            logic::Mana::default().plus(terms::ManaSymbol::Green).expect("green mana").green,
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
            logic::Mana::default()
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
            logic::Mana::default().with_phyrexian(terms::Color::Red)
        );
    }

    #[test]
    fn hybrid_phyrexian_mana_matches_its_reference_builder() {
        let card = scryfall::OracleCard {
            name: String::from("Tamiyo, Compleated Sage"),
            mana_cost: Some(String::from("{2}{G}{G/U/P}{U}")),
            type_line: String::from("Legendary Planeswalker — Tamiyo"),
            oracle_text: None,
            power: Some(String::from("2")),
            toughness: Some(String::from("2")),
        };
        assert_eq!(
            parsed_cost(&card).expect("hybrid phyrexian cost parses"),
            logic::Mana {
                generic: 2,
                green: 1,
                blue: 1,
                ..logic::Mana::default()
            }
            .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue)
        );
    }

    #[test]
    fn hybrid_mana_matches_its_reference_builder() {
        let card = scryfall::OracleCard {
            name: String::from("Kaheera, the Orphanguard"),
            mana_cost: Some(String::from("{1}{G/W}{G/W}")),
            type_line: String::from("Legendary Creature \u{2014} Cat Beast"),
            oracle_text: None,
            power: Some(String::from("3")),
            toughness: Some(String::from("2")),
        };
        assert_eq!(
            parsed_cost(&card).expect("hybrid cost parses"),
            logic::Mana {
                generic: 1,
                ..logic::Mana::default()
            }
            .with_hybrid(terms::Color::Green, terms::Color::White)
            .with_hybrid(terms::Color::Green, terms::Color::White)
        );
    }
}
