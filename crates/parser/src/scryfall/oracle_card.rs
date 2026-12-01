use atomic_delegate_macros::atomic_delegates;
use serde::Deserialize;
use vocabulary::logic;
use vocabulary::terms;

use crate::parse_error::ParseError;

#[derive(Debug, Clone, Deserialize)]
pub struct OracleCard {
    pub name: String,
    pub mana_cost: Option<String>,
    pub type_line: String,
    pub oracle_text: Option<String>,
    pub power: Option<String>,
    pub toughness: Option<String>,
}

impl OracleCard {
    pub fn load_oracle_cards(json: &str) -> Result<Vec<Self>, ParseError> {
        Ok(serde_json::from_str(json)?)
    }
}

#[atomic_delegates]
impl OracleCard {
    pub fn parse_card(&self) -> Result<terms::CardDefinition, ParseError> {}
}

#[atomic_delegates]
impl OracleCard {
    pub(crate) fn parsed_cost(&self) -> Result<logic::Cost, ParseError> {}

    pub(crate) fn card_shell(
        &self,
        cost: logic::Cost,
    ) -> Result<terms::CardDefinition, ParseError> {
    }

    pub(crate) fn text_lines(&self) -> Vec<String> {}
}

#[cfg(test)]
mod tests {
    use crate::scryfall;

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
        assert_eq!(card.text_lines(), Vec::<String>::new());
        assert!(card.parsed_cost().is_ok());
    }

    #[test]
    fn json_array_loads_named_cards() {
        let cards = scryfall::OracleCard::load_oracle_cards(
            r#"[{"name":"Grizzly Bears","mana_cost":"{1}{G}","type_line":"Creature — Bear","power":"2","toughness":"2"}]"#,
        )
        .expect("the fixture card loads");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "Grizzly Bears");
    }
}
