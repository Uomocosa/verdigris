#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn dom_click(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
    selector: &str,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let script = format!(
        "(() => {{ const e = document.querySelector({}); if (!e) return null; const r = e.getBoundingClientRect(); return {{ x: r.x + r.width / 2, y: r.y + r.height / 2 }}; }})()",
        testing::browser_battle::ElementQuery::escape_js(selector)
    );
    let text = browser_battle.wait_for_script(seat, &script, 20, selector)?;
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    let (Some(x), Some(y)) = (parsed["x"].as_f64(), parsed["y"].as_f64()) else {
        return Err(testing::browser_battle::BrowserBattle::failed(format!(
            "no position for {selector} on seat {seat}: {text:?}"
        )));
    };
    browser_battle.click_at(seat, x, y, selector, true)
}

// no test_usage necessary
