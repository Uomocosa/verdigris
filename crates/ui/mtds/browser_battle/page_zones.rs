#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn page_zones(
    browser_battle: &testing::browser_battle::BrowserBattle,
    viewer: usize,
) -> Vec<String> {
    let Ok(text) = browser_battle.eval(
            viewer,
            "JSON.stringify([...document.querySelectorAll('#elements > *')].filter(e => e.tagName === 'DIV' || e.dataset.place === 'hand').map(e => (e.dataset.place || '') + '|' + (e.dataset.owner || (e.dataset.place === 'hand' ? 'you' : '')) + '|' + (e.getAttribute('aria-label') || '') + '|tapped=' + (e.dataset.tapped || 'false')))",
        ) else {
            return Vec::new();
        };
    let mut out: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
    out.sort();
    out
}

// no test_usage necessary
