#[cfg(test)]
use std::time::{Duration, Instant};

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn wait_change(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
    state: &serde_json::Value,
    elements: &[testing::browser_battle::PageElement],
    timeout_secs: u64,
) -> bool {
    let shape = |items: &[testing::browser_battle::PageElement]| -> Vec<(String, String, bool)> {
        items.iter().map(|item| (item.place.clone(), item.name.clone(), item.can_act)).collect()
    };
    let before = shape(elements);
    let deadline =
        Instant::now().checked_add(Duration::from_secs(timeout_secs)).unwrap_or_else(Instant::now);
    while Instant::now() < deadline {
        if browser_battle
            .commander_state(seat)
            .is_ok_and(|now| now["revision"] != state["revision"])
            || browser_battle.page_elements(seat).is_ok_and(|now| shape(&now) != before)
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

// no test_usage necessary
