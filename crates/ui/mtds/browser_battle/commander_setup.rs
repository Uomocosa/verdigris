#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn commander_setup(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    browser_battle.start_video();
    let home = browser_battle.eval(0, "location.origin + location.pathname").unwrap_or_default();
    let _ = home;
    if let Some(video) = &browser_battle.video {
        video.note("Alice creates a Commander game".to_owned());
    }
    browser_battle.dom_click(0, "[data-action=\"format\"][aria-label=\"Commander 1v1\"]")?;
    browser_battle.wait_for_script(
        0,
        "document.querySelector('[data-action=\"deck\"]') !== null",
        20,
        "a deck tile",
    )?;
    browser_battle.dom_click(0, "[data-action=\"deck\"]")?;
    browser_battle.dom_click(0, "[data-action=\"create\"]")?;
    browser_battle.wait_for_script(
        0,
        "document.querySelector('#game-state')?.dataset.screen === 'waiting'",
        30,
        "the waiting screen",
    )?;
    if let Some(video) = &browser_battle.video {
        video.note("Bob joins the game".to_owned());
    }
    browser_battle.wait_for_script(
        1,
        "[...document.querySelectorAll('#elements > *')].some(e => (e.getAttribute('aria-label') || '').startsWith('Join '))",
        30,
        "Bob's waiting-games list",
    )?;
    let join_name = browser_battle
        .page_elements(1)
        .map_err(testing::browser_battle::BrowserBattle::failed)?
        .into_iter()
        .map(|item| item.name)
        .find(|name| name.starts_with("Join "))
        .ok_or_else(|| testing::browser_battle::BrowserBattle::failed("no Join element for Bob"))?;
    browser_battle.click_query(
        &testing::browser_battle::ElementQuery::new(1).place("screen").named(&join_name),
    )?;
    browser_battle.wait_for_script(
        1,
        "document.querySelector('#game-state')?.dataset.screen === 'board'",
        90,
        "Bob's board",
    )?;
    browser_battle.wait_for_script(
        0,
        "document.querySelector('#game-state')?.dataset.screen === 'board'",
        90,
        "Alice's board",
    )?;
    Ok(())
}

// no test_usage necessary
