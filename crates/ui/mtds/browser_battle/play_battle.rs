#[cfg(test)]
use crate::testing;
#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use verdigris_rule_engine::cards;

#[cfg(test)]
pub fn play_battle(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    steps: impl IntoIterator<Item = verdigris_rule_engine::testing::TestPlayerActions>,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let mut names: std::collections::HashMap<Entity, String> = std::collections::HashMap::new();
    let _count: usize =
        browser_battle.game.with_query::<(Entity, &cards::CardDefinition), usize>(|cards| {
            let mut counted = 0_usize;
            for (entity, definition) in cards.iter() {
                if let Some(first) = definition.names().first() {
                    let cards::CardName(text) = first;
                    names.insert(entity, text.clone());
                }
                counted = counted.saturating_add(1);
            }
            counted
        });
    browser_battle.card_names = names;
    testing::browser_battle::BrowserBattle::start_video_if_missing(browser_battle);
    testing::browser_battle::BrowserBattle::play_recorded(browser_battle, steps)
}

// no test_usage necessary
