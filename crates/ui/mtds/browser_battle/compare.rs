#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn compare(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let mut problems: Vec<String> = Vec::new();
    let expected_life: [i32; 2] = [
        browser_battle.game.life(browser_battle.players[0]),
        browser_battle.game.life(browser_battle.players[1]),
    ];
    let expected_step = format!("{:?}", browser_battle.game.turn().step);
    for viewer in 0..2 {
        let state_text = browser_battle
                .eval(
                    viewer,
                    "JSON.stringify((() => { const s = document.querySelector('#game-state'); return {life: s.dataset.life, step: s.dataset.step, revision: s.dataset.revision}; })())",
                )
                .map_err(testing::browser_battle::BrowserBattle::failed)?;
        let state: serde_json::Value =
            serde_json::from_str(&state_text).unwrap_or(serde_json::Value::Null);
        let page_life = state["life"].as_str().unwrap_or("");
        let wanted = format!("{},{}", expected_life[0], expected_life[1]);
        if page_life != wanted {
            problems.push(format!(
                "seat {viewer} life page={page_life:?} wanted={wanted}"
            ));
        }
        let page_step = state["step"].as_str().unwrap_or("");
        if page_step != expected_step {
            problems.push(format!(
                "seat {viewer} step page={page_step:?} wanted={expected_step:?}"
            ));
        }
        let expected_zones = browser_battle.expected_zones(viewer);
        let page_zones = browser_battle.page_zones(viewer);
        if page_zones != expected_zones {
            problems.push(format!(
                    "seat {viewer} zones differ:\n  page:    {page_zones:?}\n  expected:{expected_zones:?}"
                ));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(testing::browser_battle::BrowserBattle::failed(format!(
            "page and MockGame disagree:\n{}",
            problems.join("\n")
        )))
    }
}

// no test_usage necessary
