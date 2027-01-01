#[cfg(test)]
use crate::testing;
#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use verdigris_rule_engine::cards;

#[cfg(test)]
pub fn card_name(
    browser_battle: &testing::browser_battle::BrowserBattle,
    entity: Entity,
) -> String {
    if let Some(name) = browser_battle.card_names.get(&entity) {
        return name.clone();
    }
    browser_battle.game.get::<cards::CardDefinition>(entity).map_or_else(
        || format!("card {entity:?}"),
        |definition| {
            definition.names().first().map_or_else(String::new, |name| {
                let cards::CardName(text) = name;
                text.clone()
            })
        },
    )
}

// no test_usage necessary
