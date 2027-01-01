#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn eval(
    browser_battle: &testing::browser_battle::BrowserBattle,
    seat: usize,
    expression: &str,
) -> Result<String, String> {
    let page = browser_battle.pages[seat].clone();
    let owned = expression.to_owned();
    let value = browser_battle.runtime.block_on(async move {
        let result = page
            .evaluate(owned.as_str())
            .await
            .map_err(|error| error.to_string())?
            .into_value::<serde_json::Value>()
            .map_err(|error| error.to_string())?;
        Ok::<serde_json::Value, String>(result)
    });
    value.map(|json| match json {
        serde_json::Value::String(text) => text,
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    })
}

// no test_usage necessary
