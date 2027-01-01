#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use verdigris_rule_engine::cards;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn expected_zones(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    viewer: usize,
) -> Vec<String> {
    let zones = [
        (
            "battlefield",
            verdigris_rule_engine::zones::ZoneName::Battlefield,
        ),
        ("hand", verdigris_rule_engine::zones::ZoneName::Hand),
        (
            "graveyard",
            verdigris_rule_engine::zones::ZoneName::Graveyard,
        ),
        ("exile", verdigris_rule_engine::zones::ZoneName::Exile),
    ];
    let mut out: Vec<String> = Vec::new();
    for (seat_index, player) in browser_battle.players.iter().enumerate() {
        let owner = if seat_index == viewer {
            "you"
        } else {
            "opponent"
        };
        for (place, zone) in zones {
            if place == "hand" && seat_index != viewer {
                continue;
            }
            let Some(zone_entity) = browser_battle.game.zone_entity(*player, zone) else {
                continue;
            };
            let _added: usize = browser_battle.game.with_query::<(
                Entity,
                &cards::CardDefinition,
                &verdigris_rule_engine::zones::InZone,
                bevy::prelude::Has<cards::Tapped>,
            ), usize>(|cards| {
                let mut count = 0_usize;
                for (_, definition, in_zone, tapped) in cards.iter() {
                    if **in_zone != zone_entity {
                        continue;
                    }
                    let name = definition.names().first().map_or_else(String::new, |name| {
                        let cards::CardName(text) = name;
                        text.clone()
                    });
                    out.push(format!("{place}|{owner}|{name}|tapped={tapped}"));
                    count = count.saturating_add(1);
                }
                count
            });
        }
    }
    out.sort();
    out
}

// no test_usage necessary
