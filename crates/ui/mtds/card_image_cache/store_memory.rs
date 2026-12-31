use std::sync::Arc;

use crate::cards::{self, CardImageCache};

pub fn store_memory(
    cache: &CardImageCache,
    name: &str,
    art: Arc<Vec<u8>>,
    printed: Option<cards::PrintedCard>,
) {
    if let Ok(mut memory) = cache.memory_art.write() {
        memory.insert(name.to_owned(), art);
    }
    let mut slug = String::new();
    for character in name.to_lowercase().chars() {
        if character.is_alphanumeric() || character == '_' || character == '-' {
            slug.push(character);
        } else if character == ' ' && !slug.is_empty() && !slug.ends_with('_') {
            slug.push('_');
        }
    }
    if slug.is_empty() {
        slug.push_str("card");
    }
    let image = cards::FetchedCardImage {
        id: slug,
        artist: printed.as_ref().and_then(|data| data.artist.clone()),
        printed,
        art_crop: Vec::new(),
    };
    if let Ok(mut manifest) = cache.manifest.write() {
        manifest.record_fetch(name, &image, 0);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::cards::{self, CardImageCache};

    use super::store_memory;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        assert_eq!(cache.artist("Unknown Card"), None);
        store_memory(
            &cache,
            "Unknown Card",
            Arc::new(b"art".to_vec()),
            Some(cards::PrintedCard {
                oracle_text: String::new(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }),
        );
        assert_eq!(
            cache.art_bytes("Unknown Card"),
            Some(Arc::new(b"art".to_vec()))
        );
        assert_eq!(cache.printed("Unknown Card").unwrap().set_code, "10e");
        assert_eq!(
            cache.artist("Unknown Card").as_deref(),
            Some("D. J. Cleland-Hura")
        );
    }
}
