#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn declare_nothing(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
) -> Result<bool, verdigris_rule_engine::testing::PlayError> {
    let elements = browser_battle
        .page_elements(seat)
        .map_err(testing::browser_battle::BrowserBattle::failed)?;
    let Some(declaration) = ["No attack", "No block"].into_iter().find(|declaration| {
        elements.iter().any(|item| item.place == "button" && item.name == *declaration)
    }) else {
        return Ok(false);
    };
    let before = browser_battle.revision(seat);
    browser_battle.click_named_button(seat, declaration)?;
    browser_battle.wait_revision_both(before.saturating_add(1))?;
    Ok(declaration == "No block")
}

// no test_usage necessary
