#[cfg(test)]
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use verdigris_rule_engine::cards;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn wait_card_pictures(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let mut names: Vec<String> = Vec::new();
    let _added: usize =
        browser_battle.game.with_query::<(Entity, &cards::CardDefinition), usize>(|cards| {
            let mut count = 0_usize;
            for (_, definition) in cards.iter() {
                if let Some(name) = definition.names().first() {
                    let cards::CardName(text) = name;
                    if !names.contains(text) {
                        names.push(text.clone());
                    }
                    count = count.saturating_add(1);
                }
            }
            count
        });
    for name in &names {
        let _ = browser_battle.server.card_picture(name);
    }
    let deadline =
        Instant::now().checked_add(Duration::from_secs(120)).unwrap_or_else(Instant::now);
    loop {
        let missing: Vec<&String> = names
            .iter()
            .filter(|name| !matches!(browser_battle.server.card_picture(name).status, 200 | 404))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(testing::browser_battle::BrowserBattle::failed(format!(
                "card pictures never loaded for {missing:?}"
            )));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

// no test_usage necessary
