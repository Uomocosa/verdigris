#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn revision(browser_battle: &testing::browser_battle::BrowserBattle, seat: usize) -> u64 {
    browser_battle
        .eval(
            seat,
            "document.querySelector('#game-state')?.dataset.revision || ''",
        )
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

// no test_usage necessary
