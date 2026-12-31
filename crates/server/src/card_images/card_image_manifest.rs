use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use crate::card_images;

mod manifest_types {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Serialize};

    use crate::card_images::PrintedCard;

    #[derive(Debug, Default, Deserialize, Serialize)]
    pub struct ManifestEntry {
        pub artist: Option<String>,
        #[serde(default)]
        pub printed: Option<PrintedCard>,
        pub fetched_at: u64,
        pub negative_until: u64,
        pub failed_until: u64,
    }

    pub type EntryMap = BTreeMap<String, ManifestEntry>;
}

pub use manifest_types::{EntryMap, ManifestEntry};

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct CardImageManifest {
    #[serde(default)]
    pub names: BTreeMap<String, String>,
    #[serde(default)]
    pub entries: EntryMap,
    #[serde(default)]
    pub negative_names: BTreeMap<String, u64>,
    #[serde(default)]
    pub failed_names: BTreeMap<String, u64>,
}

#[atomic_delegates]
impl From<&Path> for CardImageManifest {
    fn from(dir: &Path) -> Self {}
}

impl CardImageManifest {
    pub fn save(&self, dir: &Path) {
        if fs::create_dir_all(dir).is_err() {
            return;
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(dir.join("manifest.json"), text);
        }
    }

    #[must_use]
    pub fn artist_for(&self, name: &str) -> Option<String> {
        let id = self.names.get(name)?;
        self.entries.get(id)?.artist.clone()
    }

    #[must_use]
    pub fn printed_for(&self, name: &str) -> Option<card_images::PrintedCard> {
        let id = self.names.get(name)?;
        self.entries.get(id)?.printed.clone()
    }
}

#[rustfmt::skip]
impl CardImageManifest {
    #[must_use] pub fn has_printed(&self, name: &str) -> bool { self.printed_for(name).is_some() }
    #[must_use] pub fn id_for(&self, name: &str) -> Option<String> { self.names.get(name).cloned() }
    #[must_use] pub fn is_negative(&self, name: &str, now: u64) -> bool { self.negative_names.get(name).is_some_and(|until| *until > now) }
    pub fn record_not_found(&mut self, name: &str, now: u64) { self.negative_names.insert(name.to_owned(), now.saturating_add(86_400)); }
    pub fn record_failure(&mut self, name: &str, now: u64) { self.failed_names.insert(name.to_owned(), now.saturating_add(300)); }
}

#[atomic_delegates]
impl CardImageManifest {
    #[must_use]
    pub fn is_blocked(&self, name: &str, now: u64) -> bool {}

    pub fn record_fetch(&mut self, name: &str, image: &card_images::FetchedCardImage, now: u64) {}

    pub fn record_printed(&mut self, name: &str, printed: &card_images::PrintedCard) {}
}

#[cfg(test)]
mod tests {
    use crate::card_images;

    use super::CardImageManifest;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let image = card_images::FetchedCardImage {
            id: "scryfall-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: None,
            art_crop: Vec::new(),
        };
        let mut manifest = CardImageManifest::default();
        manifest.record_fetch("Grizzly Bears", &image, 100);
        manifest.save(dir.path());

        let loaded = CardImageManifest::from(dir.path());
        assert_eq!(
            loaded.names.get("Grizzly Bears").map(String::as_str),
            Some("scryfall-id")
        );
        assert_eq!(
            loaded.artist_for("Grizzly Bears").as_deref(),
            Some("D. J. Cleland-Hura")
        );
    }

    #[test]
    fn negative_entry_expires_after_24_hours() {
        let mut manifest = CardImageManifest::default();
        manifest.record_not_found("Unknown Card", 100);
        assert!(manifest.is_blocked("Unknown Card", 100));
        assert!(!manifest.is_blocked("Unknown Card", 86_601));
    }

    #[test]
    fn failure_is_forgotten_after_five_minutes() {
        let mut manifest = CardImageManifest::default();
        manifest.record_failure("Grizzly Bears", 100);
        assert!(manifest.is_blocked("Grizzly Bears", 399));
        assert!(!manifest.is_blocked("Grizzly Bears", 401));
    }
}
