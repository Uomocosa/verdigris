use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use image::RgbaImage;

use crate::constants;
use crate::{CardFace, Pictures, Shape};

pub fn cached_picture(
    face: &CardFace,
    shape: Shape,
    width_px: u32,
    pictures: &Pictures,
) -> Option<Arc<RgbaImage>> {
    thread_local! {
        static PICTURE_CACHE: RefCell<HashMap<(u64, u32), Arc<RgbaImage>>> =
            RefCell::new(HashMap::new());
        static CACHE_ORDER: RefCell<VecDeque<(u64, u32)>> = const { RefCell::new(VecDeque::new()) };
    }
    let key = (face.picture_key(shape, width_px, pictures), width_px);
    if let Some(cached) = PICTURE_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let picture = Arc::new(face.draw(shape, width_px, pictures)?);
    PICTURE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let _ = cache.insert(key, Arc::clone(&picture));
        CACHE_ORDER.with(|order| {
            let mut order = order.borrow_mut();
            order.push_back(key);
            while order.len() > constants::MAX_CACHED_PICTURES {
                if let Some(oldest) = order.pop_front() {
                    if oldest != key {
                        let _ = cache.remove(&oldest);
                    }
                } else {
                    break;
                }
            }
        });
    });
    Some(picture)
}

// no test_usage necessary
