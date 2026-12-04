use crate::scryfall;

pub fn text_lines(card: &scryfall::OracleCard) -> Vec<String> {
    let mut stripped = String::new();
    let mut depth = 0_u32;
    for character in card.oracle_text.as_deref().unwrap_or("").chars() {
        if character == '(' {
            depth = depth.saturating_add(1);
        } else if character == ')' {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            stripped.push(character);
        }
    }
    stripped.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use crate::scryfall;

    use super::text_lines;

    #[test]
    fn test_usage() {
        let card = scryfall::OracleCard {
            name: String::from("Forest"),
            mana_cost: None,
            type_line: String::from("Basic Land — Forest"),
            oracle_text: Some(String::from("({T}: Add {G}.)")),
            power: None,
            toughness: None,
        };
        assert_eq!(text_lines(&card), Vec::<String>::new());
    }

    #[test]
    fn reminder_text_is_removed_but_rules_text_stays() {
        let card = scryfall::OracleCard {
            name: String::from("Llanowar Elves"),
            mana_cost: Some(String::from("{G}")),
            type_line: String::from("Creature — Elf Druid"),
            oracle_text: Some(String::from("{T}: Add {G}. ({G} is green mana.)")),
            power: Some(String::from("1")),
            toughness: Some(String::from("1")),
        };
        assert_eq!(text_lines(&card), [String::from("{T}: Add {G}.")]);
    }
}
