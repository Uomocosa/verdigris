#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn play_commander(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    browser_battle.commander_setup()?;
    let mut last_turn: u64 = 0;
    let mut idle_rounds = 0_u32;
    for _ in 0..4000_u32 {
        let state0 = browser_battle
            .commander_state(0)
            .map_err(testing::browser_battle::BrowserBattle::failed)?;
        let state1 = browser_battle
            .commander_state(1)
            .map_err(testing::browser_battle::BrowserBattle::failed)?;
        if state0["over"] == serde_json::Value::Bool(true) {
            browser_battle.wait_same_state()?;
            if state0["life"] != state1["life"] && state0["revision"] == state1["revision"] {
                return Err(testing::browser_battle::BrowserBattle::failed(format!(
                    "the pages disagree at the end: {state0} vs {state1}"
                )));
            }
            browser_battle.finish_video();
            return Ok(());
        }
        let turn = state0["turn"].as_u64().unwrap_or(0);
        if turn > 60 {
            return Err(testing::browser_battle::BrowserBattle::failed(format!(
                "no winner within 60 turns; last state Alice={state0} Bob={state1}; {}",
                browser_battle.elements_summary(0)
            )));
        }
        if turn != last_turn && last_turn != 0 {
            browser_battle.wait_same_state()?;
        }
        last_turn = turn;
        let priority0 = state0["priority"].as_i64();
        let priority1 = state1["priority"].as_i64();
        let actor = if priority0 == Some(0) {
            Some(0)
        } else if priority1 == Some(1) {
            Some(1)
        } else if state0["priority"].is_null() && state1["priority"].is_null() {
            let active = usize::try_from(state0["active"].as_u64().unwrap_or(0)).unwrap_or(0);
            if usize::try_from(state0["your"].as_u64().unwrap_or(0)).unwrap_or(0) == active {
                Some(0)
            } else if active == 1 {
                Some(1)
            } else {
                Some(active)
            }
        } else {
            None
        };
        let first = actor.unwrap_or(0);
        let mut acted = browser_battle.commander_act(first)?;
        if !acted {
            acted = browser_battle.commander_act(1_usize.saturating_sub(first))?;
        }
        idle_rounds = if acted {
            0
        } else {
            idle_rounds.saturating_add(1)
        };
        if idle_rounds >= 3 {
            return Err(testing::browser_battle::BrowserBattle::failed(format!(
                "nobody can move the game on: Alice={state0} Bob={state1}; {}; {}",
                browser_battle.elements_summary(0),
                browser_battle.elements_summary(1)
            )));
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Err(testing::browser_battle::BrowserBattle::failed(
        "the Commander game did not end within the action limit",
    ))
}

// no test_usage necessary
