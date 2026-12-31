use std::cell::RefCell;
use std::collections::HashMap;

use crate::cards;

pub fn shadow_source(
    source: &cards::TiltSource,
    _width: f32,
    glow: u32,
) -> Option<cards::TiltSource> {
    let cards::TiltSource::Picture { key, image } = source;
    let (source_width, source_height) = image.dimensions();
    let cache_key = (*key, glow, source_width, source_height);
    thread_local! {
        static SHADOW_CACHE: RefCell<HashMap<(u64, u32, u32, u32), cards::TiltSource>> =
            RefCell::new(HashMap::new());
    }
    let cached = SHADOW_CACHE.with(|cache| cache.borrow().get(&cache_key).cloned());
    if let Some(cached) = cached {
        return Some(cached);
    }
    let shadow_image = cards::TiltedImage::shadow_canvas(image, glow)?;
    let shadow = cards::TiltSource::Picture {
        key: key
            .wrapping_add(0x5eed_0000)
            .wrapping_add(u64::from(glow).wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        image: shadow_image,
    };
    SHADOW_CACHE.with(|cache| {
        cache.borrow_mut().insert(cache_key, shadow.clone());
    });
    Some(shadow)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use image::{Rgba, RgbaImage};
    use mirrorworks::Shape;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards::{CardImageCache, CardPicture, TiltSource, TiltedImage};
    use crate::testing::PreviewCard;
    use crate::views::{PLAYABLE_GLOW, SELECTED_GLOW};

    use super::shadow_source;

    #[test]
    fn test_usage() {
        let source = TiltSource::Picture {
            key: 41,
            image: Arc::new(RgbaImage::from_pixel(140, 110, Rgba([200, 30, 30, 255]))),
        };
        let shadow = shadow_source(&source, 140.0, 0).expect("shadow picture");
        let TiltSource::Picture { image, .. } = &shadow;
        assert!(image.width() > 140, "shadow canvas wider than the card");
        let orange = shadow_source(&source, 140.0, SELECTED_GLOW).expect("orange shadow");
        let cyan = shadow_source(&source, 140.0, PLAYABLE_GLOW).expect("cyan shadow");
        assert_ne!(
            shadow.key(),
            orange.key(),
            "a glow colour is part of the shadow picture"
        );
        assert_ne!(shadow.key(), cyan.key());
        assert_ne!(orange.key(), cyan.key());
    }

    #[test]
    fn shadow_draw_timing() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let picture =
            CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("bears picture");
        let source = picture.picture(Shape::Battlefield, 322).expect("battlefield picture");
        let started = Instant::now();
        let shadow = shadow_source(&source, 161.0, 0).expect("shadow picture");
        let shadow_time = started.elapsed();
        let started = Instant::now();
        let turned = TiltedImage::rotated(&shadow, 12, 225, 190).expect("turned shadow frame");
        let turned_time = started.elapsed();
        eprintln!(
            "shadow timing (battlefield card at 322px): build {shadow_time:?}, first turned frame {turned_time:?}, frame bytes {}",
            turned.as_bytes(0).map_or(0, <[u8]>::len)
        );
    }

    #[test]
    fn shadow_is_darkest_below_the_card_at_zero_and_twelve_degrees() {
        let alpha_below_above = |image: &RgbaImage| {
            let (width, height) = image.dimensions();
            let centre_x = width / 2;
            let centre_y = height / 2;
            let below = image.get_pixel(centre_x, centre_y.saturating_add(63))[3];
            let above = image.get_pixel(centre_x, centre_y.saturating_sub(63))[3];
            (below, above)
        };
        let source = TiltSource::Picture {
            key: 43,
            image: Arc::new(RgbaImage::from_pixel(140, 110, Rgba([200, 30, 30, 255]))),
        };
        let shadow = shadow_source(&source, 140.0, 0).expect("shadow picture");
        let TiltSource::Picture { image, .. } = &shadow;
        let (below, above) = alpha_below_above(image);
        assert!(below > above, "0 degrees: below {below} above {above}");

        let canvas_width = 196.0_f32;
        let canvas_height = 166.0_f32;
        let rotated = TiltedImage::rotated(&shadow, 12, 196, 166).expect("turned shadow");
        let (card_box_width, _) = TiltedImage::rotated_bounds(140.0, 110.0, 12.0);
        let (shadow_box_width, shadow_box_height) =
            TiltedImage::rotated_bounds(canvas_width, canvas_height, 12.0);
        assert!(
            shadow_box_width > card_box_width,
            "turned shadow is wider than the turned card"
        );
        let bytes = rotated.as_bytes(0).expect("frame bytes");
        let (chunks, _) = bytes.as_chunks::<4>();
        let mut pixels = Vec::with_capacity(bytes.len());
        for chunk in chunks {
            pixels.extend_from_slice(&[chunk[2], chunk[1], chunk[0], chunk[3]]);
        }
        let rotated_image = RgbaImage::from_raw(
            TiltedImage::whole_number(shadow_box_width),
            TiltedImage::whole_number(shadow_box_height),
            pixels,
        )
        .expect("turned shadow image");
        let (below, above) = alpha_below_above(&rotated_image);
        assert!(below > above, "12 degrees: below {below} above {above}");
    }
}
