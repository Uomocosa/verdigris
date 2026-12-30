use std::fs;

use crate::cards;

pub fn printed(cache: &cards::CardImageCache, name: &str) -> Option<cards::PrintedCard> {
    let snake_name = name.to_lowercase().replace(' ', "_");
    let committed = cache.committed_dir.join(format!("{snake_name}.printed.json"));
    if committed.exists() {
        let text = fs::read_to_string(&committed).ok()?;
        return serde_json::from_str(&text).ok();
    }
    let committed_art = cache.committed_dir.join(format!("{snake_name}__art_crop.jpg"));
    if committed_art.exists() {
        return None;
    }
    let manifest = cache.manifest.read().ok()?;
    manifest.printed_for(name)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, RwLock};

    use crate::cards::{self, CardImageCache, PrintedCard};

    use super::printed;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        let forest = printed(&cache, "Forest").unwrap();
        assert_eq!(forest.oracle_text, "({T}: Add {G}.)");
        assert_eq!(forest.collector_number, "301");
        assert_eq!(forest.set_code, "mdd");
        assert_eq!(forest.rarity, "common");
        assert_eq!(forest.artist.as_deref(), Some("Samuele Bandini"));
        assert_eq!(forest.year, 2027);
        assert!(forest.set_symbol_svg.as_deref().is_some_and(|svg| svg.contains("<svg")));
        let grizzly = printed(&cache, "Grizzly Bears").unwrap();
        assert_eq!(grizzly.oracle_text, "");
        assert_eq!(grizzly.set_code, "10e");
        assert_eq!(grizzly.rarity, "common");
        assert_eq!(grizzly.year, 2007);
        assert_eq!(printed(&cache, "Unknown Card"), None);
    }

    #[test]
    fn cached_printing_is_read_from_the_manifest() {
        fn bears() -> PrintedCard {
            PrintedCard {
                oracle_text: String::new(),
                flavor_text: Some("Flavour.".to_owned()),
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let mut manifest = cards::CardImageManifest::default();
        let image = cards::FetchedCardImage {
            id: "bears-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: Some(bears()),
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Cached Bears", &image, 0);
        let cache = CardImageCache {
            manifest: Arc::new(RwLock::new(manifest)),
            ..CardImageCache::offline()
        };
        assert_eq!(printed(&cache, "Cached Bears"), Some(bears()));
    }

    #[test]
    fn old_cache_entry_without_printed_data_is_none() {
        let mut manifest = cards::CardImageManifest::default();
        let image = cards::FetchedCardImage {
            id: "old-id".to_owned(),
            artist: None,
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Old Card", &image, 0);
        let cache = CardImageCache {
            manifest: Arc::new(RwLock::new(manifest)),
            ..CardImageCache::offline()
        };
        assert_eq!(printed(&cache, "Old Card"), None);
    }
}
