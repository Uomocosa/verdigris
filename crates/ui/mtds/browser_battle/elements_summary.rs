#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn elements_summary(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
) -> String {
    match browser_battle.page_elements(seat) {
        Ok(elements) => {
            let shown: Vec<String> = elements
                .iter()
                .take(24)
                .map(|item| {
                    format!(
                        "[{} {:?} card={:?} taps={} atk={} rect={:?}]",
                        item.place, item.name, item.card, item.tapped, item.attacking, item.rect
                    )
                })
                .collect();
            format!("elements: {}", shown.join(" "))
        }
        Err(error) => format!("elements unreadable: {error}"),
    }
}

// no test_usage necessary
