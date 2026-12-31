use mirrorworks::EmbeddedFiles;

use crate::CardSnapshot;

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

pub fn rules_text(card: &CardSnapshot) -> Vec<String> {
    let snake_name = card.name().to_lowercase().replace(' ', "_");
    EmbeddedFiles::text(std::path::Path::new(&format!(
        "{CARD_ASSET_DIR}{snake_name}.oracle.txt"
    )))
    .unwrap_or_default()
    .lines()
    .map(str::to_owned)
    .collect()
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::testing::PreviewCard;
    use crate::{CardSnapshot, EngineHost};

    use super::rules_text;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let forest =
            CardSnapshot::from_zone(&mut host.game, player, verdigris_rule_engine::HAND, player)
                .into_iter()
                .find(|card| card.name() == "Forest")
                .expect("a Forest in hand");
        assert_eq!(rules_text(&forest), vec!["({T}: Add {G}.)"]);
        let bears = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        assert_eq!(rules_text(&bears), Vec::<String>::new());
    }
}
