use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn mana_cost(card: &CardSnapshot) -> Vec<cards::ManaSymbol> {
    card.definition.as_ref().map_or_else(Vec::new, |definition| definition.cost.printed_symbols())
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards;

    use crate::{CardSnapshot, CardVisibility, EngineHost};

    use super::mana_cost;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let bears =
            CardSnapshot::from_zone(&mut host.game, player, verdigris_rule_engine::HAND, player)
                .into_iter()
                .find(|card| card.name() == "Grizzly Bears")
                .expect("Grizzly Bears in hand");
        assert_eq!(
            mana_cost(&bears),
            vec![cards::ManaSymbol::Generic(1), cards::ManaSymbol::Green]
        );
        let hidden = CardSnapshot::from_engine(
            bears.entity,
            None,
            None,
            None,
            None,
            None,
            CardVisibility::Back,
            false,
            false,
        );
        assert_eq!(mana_cost(&hidden), Vec::<cards::ManaSymbol>::new());
    }
}
