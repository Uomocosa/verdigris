#[cfg(test)]
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn find(
    browser_battle: &testing::browser_battle::BrowserBattle,
    query: &testing::browser_battle::ElementQuery,
    timeout_secs: u64,
) -> Result<testing::browser_battle::FoundElement, verdigris_rule_engine::testing::PlayError> {
    let front = browser_battle.pages[query.seat].clone();
    browser_battle.runtime.block_on(async move {
        let _ = front.bring_to_front().await;
    });
    let script = query.finder_script();
    let deadline =
        Instant::now().checked_add(Duration::from_secs(timeout_secs)).unwrap_or_else(Instant::now);
    loop {
        match browser_battle.eval(query.seat, &script) {
            Ok(text) if text != "null" && !text.is_empty() => {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) {
                    let x = parsed["x"].as_f64().unwrap_or(0.0);
                    let y = parsed["y"].as_f64().unwrap_or(0.0);
                    let label = query.name.clone().unwrap_or_else(|| {
                        format!("place={}", query.place.as_deref().unwrap_or("?"))
                    });
                    return Ok(testing::browser_battle::FoundElement {
                        seat: query.seat,
                        x,
                        y,
                        label,
                    });
                }
            }
            Ok(_) | Err(_) => {}
        }
        if Instant::now() >= deadline {
            return Err(testing::browser_battle::BrowserBattle::failed(format!(
                "nothing found: {}; {}",
                query.description(),
                browser_battle.elements_summary(query.seat)
            )));
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

// no test_usage necessary
