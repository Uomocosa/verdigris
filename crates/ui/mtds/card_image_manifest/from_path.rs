use std::fs;
use std::path::Path;

use crate::cards;

pub fn from_path(dir: &Path) -> cards::CardImageManifest {
    let Ok(text) = fs::read_to_string(dir.join("manifest.json")) else {
        return cards::CardImageManifest::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::from_path;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("manifest.json"),
            "{\"names\":{\"bears\":\"id\"}}",
        )
        .unwrap();
        let manifest = from_path(dir.path());
        assert_eq!(manifest.names.get("bears").map(String::as_str), Some("id"));
    }
}
