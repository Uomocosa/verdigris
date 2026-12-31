#[cfg(not(target_family = "wasm"))]
use std::time::Duration;

use serde_json::Value;

use crate::card_images;

#[cfg(not(target_family = "wasm"))]
pub fn set_symbol_svg(
    source: &card_images::ScryfallImageSource,
    metadata: &Value,
) -> Option<String> {
    let set_code = metadata.get("set")?.as_str()?.to_owned();
    if let Ok(icons) = source.set_icons.lock()
        && let Some(icon) = icons.get(&set_code)
    {
        return icon.clone();
    }
    let get = |url: &str, accept: &str| {
        let response = source
            .http_client()?
            .get(url)
            .header("User-Agent", &source.user_agent)
            .header("Accept", accept)
            .send()
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        response.text().ok()
    };
    let icon = (|| {
        let set_uri = metadata.get("set_uri")?.as_str()?;
        std::thread::sleep(Duration::from_millis(100));
        let set: Value = serde_json::from_str(&get(set_uri, "application/json")?).ok()?;
        let icon_uri = set.get("icon_svg_uri")?.as_str()?;
        std::thread::sleep(Duration::from_millis(100));
        get(icon_uri, "image/svg+xml")
    })();
    if let Ok(mut icons) = source.set_icons.lock() {
        icons.insert(set_code, icon.clone());
    }
    icon
}

#[cfg(target_family = "wasm")]
pub fn set_symbol_svg(
    _source: &card_images::ScryfallImageSource,
    _metadata: &Value,
) -> Option<String> {
    let _ = _source;
    None
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use serde_json::json;

    use crate::card_images;

    use super::set_symbol_svg;

    #[test]
    fn test_usage() {
        let mut source = card_images::ScryfallImageSource::try_new().unwrap();
        source.set_icons = Mutex::new(BTreeMap::from([(
            "10e".to_owned(),
            Some("<svg>cached</svg>".to_owned()),
        )]));
        let metadata = json!({ "set": "10e" });
        assert_eq!(
            set_symbol_svg(&source, &metadata).as_deref(),
            Some("<svg>cached</svg>")
        );
        let without_set = json!({});
        assert_eq!(set_symbol_svg(&source, &without_set), None);
        let without_icon_uri = json!({ "set": "zzz" });
        assert_eq!(set_symbol_svg(&source, &without_icon_uri), None);
        assert_eq!(
            card_images::ScryfallImageSource::set_symbol_svg(&source, &metadata).as_deref(),
            Some("<svg>cached</svg>")
        );
    }
}
