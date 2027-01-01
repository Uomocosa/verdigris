#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use verdigris_rule_engine::cards;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn same_name_occurrence(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    entity: Entity,
) -> usize {
    let target = browser_battle.card_name(entity);
    let mut entities: Vec<Entity> = Vec::new();
    let _found: usize =
        browser_battle.game.with_query::<(Entity, &cards::CardDefinition), usize>(|cards| {
            let mut count = 0_usize;
            for (candidate, definition) in cards.iter() {
                if definition.names().first().is_some_and(|name| {
                    let cards::CardName(text) = name;
                    *text == target
                }) {
                    entities.push(candidate);
                    count = count.saturating_add(1);
                }
            }
            count
        });
    entities.sort_by_key(|candidate| candidate.index());
    entities.iter().position(|candidate| *candidate == entity).unwrap_or(0)
}

// no test_usage necessary
