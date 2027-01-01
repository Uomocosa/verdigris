#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn drop_battle(browser_battle: &mut testing::browser_battle::BrowserBattle) {
    testing::browser_battle::BrowserBattle::flush_at_drop(browser_battle);
    testing::browser_battle::BrowserBattle::finish_and_close_browser(browser_battle);
    testing::browser_battle::BrowserBattle::shutdown_server(browser_battle);
}

// no test_usage necessary
