use bevy::prelude::{Entity, Has};
use verdigris_rule_engine::cards;
use verdigris_rule_engine::counters;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{CardSnapshot, CardVisibility, CounterSnapshot, ManaPip};

pub fn from_zone(
    game: &mut testing::MockGame,
    owner: testing::TestPlayer,
    zone: zones::Zone,
    viewer: testing::TestPlayer,
) -> Vec<CardSnapshot> {
    let visibility = match zone {
        zones::Zone::Hand if owner == viewer => CardVisibility::Front,
        zones::Zone::Hand | zones::Zone::Library => CardVisibility::Back,
        _ => CardVisibility::Front,
    };
    let zone_entity = game.zone_entity(owner, zone);
    let mut snapshots: Vec<CardSnapshot> = game.with_query::<(
        Entity,
        &cards::CardDefinition,
        &zones::InZone,
        Has<cards::Tapped>,
        Option<&counters::Counters>,
    ), _>(|found| {
        found
            .iter()
            .filter(|(_, _, in_zone, _, _)| Some(***in_zone) == zone_entity)
            .map(|(entity, definition, _, tapped, held)| CardSnapshot {
                entity,
                name: definition.name.as_str().to_owned(),
                tapped,
                is_land: definition.type_line.types.contains(&cards::CardType::Land),
                power_toughness: definition.power_toughness,
                mana_cost: ManaPip::from_cost(&definition.cost),
                type_line: CardSnapshot::type_line(definition.name.as_str(), &definition.type_line),
                rules_text: CardSnapshot::rules_text(definition.name.as_str()),
                colors: definition.colors(),
                base_power_toughness: definition.power_toughness,
                counters: held.map_or_else(Vec::new, |held| {
                    let mut counters: Vec<CounterSnapshot> = held
                        .iter()
                        .map(|(kind, amount)| CounterSnapshot {
                            label: CardSnapshot::counter_label(kind),
                            amount: *amount,
                        })
                        .collect();
                    counters.sort_by(|left, right| left.label.cmp(&right.label));
                    counters
                }),
                visibility,
                playable: false,
            })
            .collect()
    });
    for snapshot in &mut snapshots {
        snapshot.power_toughness = game.pt(snapshot.entity).or(snapshot.power_toughness);
    }
    snapshots
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;

    use crate::{CardVisibility, EngineHost};

    use super::from_zone;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        assert_eq!(from_zone(&mut host.game, player, HAND, player).len(), 7);
    }

    #[test]
    fn hands_face_the_viewer_and_libraries_show_backs() {
        use verdigris_rule_engine::LIBRARY;

        let mut host = EngineHost::new_two_player();
        let [player, opponent] = host.players;
        let mine = from_zone(&mut host.game, player, HAND, player);
        assert_eq!(mine.len(), 7);
        assert!(mine.iter().all(|card| card.visibility == CardVisibility::Front));
        let theirs = from_zone(&mut host.game, opponent, HAND, player);
        assert_eq!(theirs.len(), 7);
        assert!(theirs.iter().all(|card| card.visibility == CardVisibility::Back));
        let library = from_zone(&mut host.game, player, LIBRARY, player);
        assert_eq!(library.len(), 20);
        assert!(library.iter().all(|card| card.visibility == CardVisibility::Back));
    }
}
