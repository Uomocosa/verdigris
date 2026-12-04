use std::fs;

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

pub fn rules_text(name: &str) -> Vec<String> {
    let snake_name = name.to_lowercase().replace(' ', "_");
    fs::read_to_string(format!("{CARD_ASSET_DIR}{snake_name}.oracle.txt"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::CardSnapshot;

    #[test]
    fn test_usage() {
        assert_eq!(CardSnapshot::rules_text("Forest"), vec!["({T}: Add {G}.)"]);
        assert_eq!(
            CardSnapshot::rules_text("Grizzly Bears"),
            Vec::<String>::new()
        );
        assert_eq!(
            CardSnapshot::rules_text("No Such Card"),
            Vec::<String>::new()
        );
    }
}
