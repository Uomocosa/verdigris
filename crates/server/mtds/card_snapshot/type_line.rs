use crate::CardSnapshot;

pub fn type_line(card: &CardSnapshot) -> String {
    card.definition.as_ref().map_or_else(String::new, |definition| definition.type_line.to_string())
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;
    use crate::snapshot;

    use super::type_line;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let bears = snapshot::CardSnapshot::from_zone(
            &mut host.game,
            player,
            verdigris_rule_engine::HAND,
            player,
        )
        .into_iter()
        .find(|card| card.name() == "Grizzly Bears")
        .expect("Grizzly Bears in hand");
        assert_eq!(type_line(&bears), "Creature — Bear");
    }
}
