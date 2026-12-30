use crate::constants;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub fn noise_tile(href: &str) -> Option<Arc<Vec<u8>>> {
    static TILES: OnceLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> = OnceLock::new();
    let rest = href.strip_prefix("card-noise:")?;
    let mut parts = rest.split(':');
    let seed = parts.next()?.parse::<u32>().ok()?;
    let frequency_x = f32::from_bits(parts.next()?.parse::<u32>().ok()?);
    let frequency_y = f32::from_bits(parts.next()?.parse::<u32>().ok()?);
    let width = parts.next().map_or(Some(constants::NOISE_TILE_SIZE), |part| {
        part.parse::<u32>().ok()
    })?;
    let height = parts.next().map_or(Some(width), |part| part.parse::<u32>().ok())?;
    if parts.next().is_some() || width == 0 || height == 0 {
        return None;
    }
    let tiles = TILES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(cache) = tiles.lock()
        && let Some(tile) = cache.get(href)
    {
        return Some(Arc::clone(tile));
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {width} {height}\"><defs><filter id=\"tile\" x=\"0\" y=\"0\" width=\"100%\" \
         height=\"100%\" color-interpolation-filters=\"sRGB\">\
         <feTurbulence type=\"turbulence\" baseFrequency=\"{frequency_x} {frequency_y}\" \
         numOctaves=\"3\" seed=\"{seed}\" stitchTiles=\"stitch\"/>\
         <feColorMatrix values=\"0 0 0 0 1 0 0 0 0 1 2.6 0 0 0 -.62\"/></filter></defs>\
         <rect width=\"{width}\" height=\"{height}\" filter=\"url(#tile)\"/></svg>"
    );
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    for pixel in pixmap.data_mut().chunks_mut(4) {
        let [red, green, blue, alpha] = pixel else {
            continue;
        };
        let alpha = u32::from(*alpha);
        if alpha == 0 {
            *red = 0;
            *green = 0;
            *blue = 0;
        } else if alpha < 255 {
            for channel in [red, green, blue] {
                let straight = u32::from(*channel)
                    .saturating_mul(255)
                    .saturating_add(alpha >> 1)
                    .checked_div(alpha)
                    .unwrap_or(255);
                *channel = u8::try_from(straight.min(255)).unwrap_or(u8::MAX);
            }
        }
    }
    let tile = Arc::new(pixmap.encode_png().ok()?);
    if let Ok(mut cache) = tiles.lock() {
        if let Some(kept) = cache.get(href) {
            return Some(Arc::clone(kept));
        }
        let _ = cache.insert(href.to_owned(), Arc::clone(&tile));
    }
    Some(tile)
}

// no test_usage necessary
