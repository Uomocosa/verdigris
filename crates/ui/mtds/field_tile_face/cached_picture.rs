use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use image::RgbaImage;

use crate::cards;

pub fn cached_picture(
    face: &cards::FieldTileFace,
    width_px: u32,
    height_px: u32,
) -> Option<Arc<RgbaImage>> {
    thread_local! {
        static PICTURE_CACHE: RefCell<HashMap<(u64, u32, u32), Arc<RgbaImage>>> =
            RefCell::new(HashMap::new());
    }
    let key = (face.picture_key(), width_px, height_px);
    if let Some(cached) = PICTURE_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let picture = Arc::new(face.draw(width_px, height_px)?);
    PICTURE_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(key, Arc::clone(&picture));
    });
    Some(picture)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::cached_picture;

    #[test]
    fn test_usage() {
        let face =
            cards::FieldTileFace::from(&PreviewCard::new((GRIZZLY_BEARS.definition)()).build());
        let first = cached_picture(&face, 121, 110).expect("drawn tile");
        let cached = cached_picture(&face, 121, 110).expect("cached tile");
        let other = cached_picture(&face, 122, 110).expect("other size");
        assert!(Arc::ptr_eq(&first, &cached));
        assert!(!Arc::ptr_eq(&first, &other));
    }
}
