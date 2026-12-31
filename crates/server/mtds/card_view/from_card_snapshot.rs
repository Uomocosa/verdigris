use crate::{CardSnapshot, CardView, ManaCostSymbol};

pub fn from_card_snapshot(card: &CardSnapshot) -> CardView {
    if card.definition.is_none() {
        return CardView {
            id: card.entity.to_bits(),
            origin_id: card.origin_entity.to_bits(),
            visibility: card.visibility,
            name: None,
            type_line: None,
            current_type_line: None,
            power_toughness: None,
            printed_power_toughness: None,
            gained_keywords: Vec::new(),
            lost_keywords: Vec::new(),
            mana_cost: None,
            cost_now: None,
            colors: Vec::new(),
            keywords: Vec::new(),
            counters: Vec::new(),
            flags: 0,
            attacking_seat: None,
            blocking_id: None,
        };
    }
    let keyword_ids = |keywords: &[verdigris_rule_engine::keywords::Keyword]| {
        keywords.iter().map(|keyword| (*keyword.id).to_owned()).collect::<Vec<String>>()
    };
    CardView {
        id: card.entity.to_bits(),
        origin_id: card.origin_entity.to_bits(),
        visibility: card.visibility,
        name: Some(card.name().to_owned()),
        type_line: Some(card.type_line()),
        current_type_line: Some(card.current_type_line()),
        power_toughness: card.power_toughness(),
        printed_power_toughness: card.printed_power_toughness(),
        gained_keywords: keyword_ids(&card.gained_keywords()),
        lost_keywords: keyword_ids(&card.lost_keywords()),
        mana_cost: Some(card.mana_cost().into_iter().map(ManaCostSymbol::from).collect()),
        cost_now: card
            .cost_now
            .as_ref()
            .map(|cost| cost.iter().copied().map(ManaCostSymbol::from).collect()),
        colors: card.colors(),
        keywords: keyword_ids(&card.keywords_now()),
        counters: card.counter_labels(),
        flags: (if card.is_tapped() {
            CardView::IS_TAPPED
        } else {
            0
        }) | (if card.is_playable() {
            CardView::IS_PLAYABLE
        } else {
            0
        }) | (if card.has_mana_ability() {
            CardView::HAS_MANA_ABILITY
        } else {
            0
        }) | (if card.lost_all_abilities() {
            CardView::LOST_ALL_ABILITIES
        } else {
            0
        }),
        attacking_seat: card.attacking_seat,
        blocking_id: card.blocking_id,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::testing::{LIGHTNING_BOLT, MockGame, P1, P2};

    use crate::snapshot;
    use crate::{CardView, EngineHost};

    use super::from_card_snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let bears = snapshot::CardSnapshot::from_zone(&mut host.game, player, HAND, player)
            .into_iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in hand");
        let view = from_card_snapshot(&bears);
        assert_eq!(view.name.as_deref(), Some("Grizzly Bears"));
        assert_eq!(view.power_toughness, bears.power_toughness());
        assert_eq!(
            view.printed_power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        assert!(view.is_creature());
        assert!(!view.is_land());
        assert!(!view.is_instant());
        assert!(!view.has_mana_ability());
        assert!(!view.lost_all_abilities());
        assert_eq!(view.gained_keywords, Vec::<String>::new());
        assert_eq!(view.lost_keywords, Vec::<String>::new());
        assert_eq!(view.counters.len(), 0);

        let forest = snapshot::CardSnapshot::from_zone(&mut host.game, player, HAND, player)
            .into_iter()
            .find(|card| card.name() == "Forest")
            .expect("Forest in hand");
        let forest = from_card_snapshot(&forest);
        assert!(forest.is_land());
        assert!(forest.has_mana_ability());
        assert_eq!(forest.printed_power_toughness, None);

        let (mut game, [p1, p2]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let shown_to_p2 = snapshot::CardSnapshot::from_zone(&mut game, p1, HAND, p2)
            .into_iter()
            .next()
            .expect("P1's drawn card");
        let hidden = CardView::from(&shown_to_p2);
        assert_eq!(hidden.name, None);
        assert_eq!(hidden.mana_cost, None);
        assert_eq!(hidden.keywords, Vec::<String>::new());
        assert_eq!(hidden.printed_power_toughness, None);
        assert_eq!(hidden.gained_keywords, Vec::<String>::new());
        assert_eq!(hidden.lost_keywords, Vec::<String>::new());
        assert!(!hidden.is_land() && !hidden.is_creature() && !hidden.is_instant());
        assert!(!hidden.has_mana_ability() && !hidden.lost_all_abilities());
        assert_eq!(hidden.id, shown_to_p2.entity.to_bits());
    }
}
