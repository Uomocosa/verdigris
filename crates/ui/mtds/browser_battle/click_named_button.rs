#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn click_named_button(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
    label: &str,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    browser_battle
        .click_query(&testing::browser_battle::ElementQuery::new(seat).place("button").named(label))
}

// no test_usage necessary
