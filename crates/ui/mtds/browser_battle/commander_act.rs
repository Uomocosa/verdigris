#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn commander_act(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
) -> Result<bool, verdigris_rule_engine::testing::PlayError> {
    let state = browser_battle
        .commander_state(seat)
        .map_err(testing::browser_battle::BrowserBattle::failed)?;
    let elements = browser_battle
        .page_elements(seat)
        .map_err(testing::browser_battle::BrowserBattle::failed)?;
    if let Some(plus) = elements.iter().find(|item| item.name.ends_with(" plus")) {
        for _ in 0..20 {
            browser_battle.click_element(seat, plus, false)?;
        }
    }
    let life: i64 = state["life"]
        .as_str()
        .and_then(|text| text.split(',').nth(seat))
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| {
            testing::browser_battle::BrowserBattle::failed(format!("no life total: {state}"))
        })?;
    let is_blocking = elements.iter().any(|item| item.name == "No block") && life <= 12;
    let blocker = elements.iter().find(|item| {
        is_blocking && item.can_act && !item.tapped && item.owner.as_deref() == Some("you")
    });
    let attacker =
        elements.iter().find(|item| item.attacking && item.owner.as_deref() == Some("opponent"));
    if let (Some(blocker), Some(attacker)) = (blocker, attacker) {
        browser_battle.click_element(seat, blocker, true)?;
        browser_battle.click_element(seat, attacker, true)?;
        let block = testing::browser_battle::ElementQuery::new(seat).place("button").named("Block");
        if browser_battle.find_optional(&block, 2).is_some() {
            browser_battle.note(format!(
                "{} blocks {} with {}",
                testing::browser_battle::BrowserBattle::player_label(seat),
                attacker.name,
                blocker.name
            ));
            browser_battle.click_query_timeout(&block, 5)?;
            return Ok(true);
        }
    }
    for (item, text) in
        testing::browser_battle::BrowserBattle::commander_choices(seat, &state, &elements)
    {
        let key = format!(
            "{seat}:{}:{}:{:?}:{}",
            state["turn"], item.name, item.card, item.place
        );
        let is_spell = item.place == "hand" || item.place == "command";
        if is_spell && !browser_battle.tried.insert(key) {
            continue;
        }
        browser_battle.note(text);
        browser_battle.click_element(seat, &item, true)?;
        bevy::log::debug!(seat, item = item.name, "battle: clicked");
        let has_changed = browser_battle.wait_change(seat, &state, &elements, 3);
        bevy::log::debug!(seat, has_changed, "battle: waited for the page");
        if has_changed {
            return Ok(true);
        }
    }
    Ok(false)
}

// no test_usage necessary
