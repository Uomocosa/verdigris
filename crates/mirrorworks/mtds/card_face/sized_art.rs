use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::sync::Arc;

use image::GenericImageView;

use crate::constants;

pub fn sized_art(art: &Arc<Vec<u8>>, target_w: u32, target_h: u32) -> Option<Arc<Vec<u8>>> {
    thread_local! {
        static ART_CACHE: RefCell<HashMap<u64, Arc<Vec<u8>>>> = RefCell::new(HashMap::new());
        static ART_ORDER: RefCell<VecDeque<u64>> = const { RefCell::new(VecDeque::new()) };
    }
    if art.is_empty() || target_w == 0 || target_h == 0 {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    art.as_slice().hash(&mut hasher);
    art.len().hash(&mut hasher);
    target_w.hash(&mut hasher);
    target_h.hash(&mut hasher);
    let key = hasher.finish();
    if let Some(hit) = ART_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(hit);
    }
    let decoded = image::ImageReader::new(Cursor::new(art.as_slice()))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let (source_w, source_h) = decoded.dimensions();
    let wide = u64::from(target_w).saturating_mul(u64::from(source_h));
    let tall = u64::from(target_h).saturating_mul(u64::from(source_w));
    let (new_w, new_h) = if wide >= tall {
        let w = target_w.min(source_w);
        let h = u32::try_from(
            u64::from(source_h).saturating_mul(u64::from(w)).div_ceil(u64::from(source_w)),
        )
        .ok()?
        .min(source_h);
        (w, h.max(1))
    } else {
        let h = target_h.min(source_h);
        let w = u32::try_from(
            u64::from(source_w).saturating_mul(u64::from(h)).div_ceil(u64::from(source_h)),
        )
        .ok()?
        .min(source_w);
        (w.max(1), h)
    };
    let resized = if (new_w, new_h) == (source_w, source_h) {
        decoded.to_rgba8()
    } else {
        decoded.resize_exact(new_w, new_h, image::imageops::FilterType::Triangle).to_rgba8()
    };
    let size = tiny_skia::IntSize::from_wh(new_w, new_h)?;
    let pixmap = tiny_skia::Pixmap::from_vec(resized.into_raw(), size)?;
    let png = Arc::new(pixmap.encode_png().ok()?);
    ART_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(kept) = cache.get(&key) {
            return Some(Arc::clone(kept));
        }
        let _ = cache.insert(key, Arc::clone(&png));
        ART_ORDER.with(|order| {
            let mut order = order.borrow_mut();
            order.push_back(key);
            while order.len() > constants::MAX_SIZED_ART {
                match order.pop_front() {
                    Some(oldest) => {
                        let _ = cache.remove(&oldest);
                    }
                    None => break,
                }
            }
        });
        Some(png)
    })
}

// no test_usage necessary
