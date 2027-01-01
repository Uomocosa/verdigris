#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn wait_revision(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
    at_least: u64,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    if browser_battle.wait_revision_timeout(seat, at_least, 25) {
        return Ok(());
    }
    let current = browser_battle.revision(seat);
    let toast = browser_battle
        .eval(seat, "document.querySelector('#toast')?.textContent || ''")
        .unwrap_or_default();
    let at_point = {
        let (click_seat, cx, cy) =
            browser_battle.last_click.lock().map_or((0, 0.0, 0.0), |held| *held);
        let _ = click_seat;
        browser_battle.eval(
                seat,
                &format!(
                    "(() => {{ const e = document.elementFromPoint({cx:.0}, {cy:.0}); return location.href + ' focus=' + document.hasFocus() + ' el=' + (e ? e.tagName + '.' + e.className + ' place=' + (e.dataset.place || '') : 'none'); }})()"
                ),
            )
            .unwrap_or_default()
    };
    Err(testing::browser_battle::BrowserBattle::failed(format!(
        "seat {seat} never reached revision {at_least} (at {current}, toast={toast:?}, at_point={at_point:?}); {}",
        browser_battle.elements_summary(seat)
    )))
}

// no test_usage necessary
