#[cfg(test)]
use crate::testing;
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
pub fn click_at(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
    x: f64,
    y: f64,
    label: &str,
    with_ring: bool,
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let page = browser_battle.pages[seat].clone();
    let label = label.to_owned();
    if let Ok(mut held) = browser_battle.last_click.lock() {
        *held = (seat, x, y);
    }
    browser_battle.runtime.block_on(async {
        use chromiumoxide::cdp::browser_protocol::input::{
            DispatchMouseEventParams, DispatchMouseEventType, MouseButton,
        };
        page.bring_to_front()
            .await
            .map_err(|error| testing::browser_battle::BrowserBattle::failed(error.to_string()))?;
        for _ in 0..25 {
            let visible = page
                .evaluate("document.visibilityState")
                .await
                .ok()
                .and_then(|result| result.into_value::<String>().ok());
            if visible.as_deref() == Some("visible") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        let raf_start = page
            .evaluate(
                "(() => { if (!window.__bbRafLoop) { window.__bbRafLoop = true; window.__bbRaf = 0; const step = () => { window.__bbRaf += 1; requestAnimationFrame(step); }; requestAnimationFrame(step); } return window.__bbRaf; })()",
            )
            .await
            .ok()
            .and_then(|result| result.into_value::<u64>().ok())
            .unwrap_or(0);
        let raf_deadline = tokio::time::Instant::now().checked_add(Duration::from_secs(5)).unwrap_or_else(tokio::time::Instant::now);
        loop {
            let frames = page
                .evaluate("window.__bbRaf || 0")
                .await
                .ok()
                .and_then(|result| result.into_value::<u64>().ok())
                .unwrap_or(0);
            if frames >= raf_start.saturating_add(2) || tokio::time::Instant::now() >= raf_deadline {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        if with_ring {
            let ring = format!(
                "(() => {{ const d = document.createElement('div'); d.style.cssText = \
                     'position:fixed;left:{:.0}px;top:{:.0}px;width:28px;height:28px;\
                     border:3px solid #f3ead0;border-radius:50%;background:rgba(20,24,28,.35);\
                     z-index:9999;pointer-events:none;'; document.body.appendChild(d); \
                     setTimeout(() => d.remove(), 320); return 'ok'; }})()",
                x - 14.0,
                y - 14.0
            );
            let _ = page.evaluate(ring.as_str()).await;
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        let _ = label;
        let moved = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MouseMoved)
            .x(x)
            .y(y)
            .build();
        page.execute(moved.map_err(testing::browser_battle::BrowserBattle::failed)?)
            .await
            .map_err(|error| testing::browser_battle::BrowserBattle::failed(error.to_string()))?;
        tokio::time::sleep(Duration::from_millis(100)).await;
        let pressed = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MousePressed)
            .x(x)
            .y(y)
            .button(MouseButton::Left)
            .buttons(1_i64)
            .click_count(1_i64)
            .build();
        page.execute(pressed.map_err(testing::browser_battle::BrowserBattle::failed)?)
            .await
            .map_err(|error| testing::browser_battle::BrowserBattle::failed(error.to_string()))?;
        tokio::time::sleep(Duration::from_millis(60)).await;
        let released = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MouseReleased)
            .x(x)
            .y(y)
            .button(MouseButton::Left)
            .click_count(1_i64)
            .build();
        page.execute(released.map_err(testing::browser_battle::BrowserBattle::failed)?)
            .await
            .map_err(|error| testing::browser_battle::BrowserBattle::failed(error.to_string()))?;
        Ok(())
    })
}

// no test_usage necessary
