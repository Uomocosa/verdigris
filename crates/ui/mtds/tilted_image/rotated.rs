use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, imageops};
use smallvec::smallvec;

use crate::cards;

const PROTECTED_BYTES: usize = 24 * 1024 * 1024;
const PROTECTED_FRAMES: usize = 128;
const PROBATION_BYTES: usize = 6 * 1024 * 1024;
const PROBATION_FRAMES: usize = 32;

pub fn rotated(
    source: &cards::TiltSource,
    degrees: i32,
    width_px: u32,
    height_px: u32,
) -> Option<Arc<RenderImage>> {
    type Frames = HashMap<cards::RotatedFrameKey, (Arc<RenderImage>, usize)>;
    thread_local! {
        static ROTATED_CACHE: RefCell<(Frames, VecDeque<cards::RotatedFrameKey>, Frames, VecDeque<cards::RotatedFrameKey>)> =
            RefCell::new((HashMap::new(), VecDeque::new(), HashMap::new(), VecDeque::new()));
    }
    let degrees = degrees.rem_euclid(360);
    let key = (source.key(), degrees, width_px, height_px);
    let cached = ROTATED_CACHE.with(|cache| {
        let (probation, probation_order, protected, protected_order) = &mut *cache.borrow_mut();
        if let Some((image, bytes)) = protected.remove(&key) {
            protected_order.retain(|candidate| candidate != &key);
            protected_order.push_back(key);
            let image = Arc::clone(&image);
            let _ = protected.insert(key, (image.clone(), bytes));
            return Some(image);
        }
        if let Some((image, bytes)) = probation.remove(&key) {
            probation_order.retain(|candidate| candidate != &key);
            let image = Arc::clone(&image);
            let _ = protected.insert(key, (image.clone(), bytes));
            protected_order.push_back(key);
            while protected.len() > PROTECTED_FRAMES
                || protected.values().map(|(_, bytes)| *bytes).sum::<usize>() > PROTECTED_BYTES
            {
                let Some(oldest) = protected_order.pop_front() else {
                    break;
                };
                let _ = protected.remove(&oldest);
            }
            return Some(image);
        }
        None
    });
    if let Some(image) = cached {
        return Some(image);
    }
    let whole_degrees = i16::try_from(degrees).unwrap_or(0);
    let mut bgra = match degrees {
        0 | 90 | 180 | 270 => {
            let image_source = source.display_source(width_px, height_px)?;
            match degrees {
                0 => image_source.as_ref().clone(),
                90 => imageops::rotate90(image_source.as_ref()),
                180 => imageops::rotate180(image_source.as_ref()),
                _ => imageops::rotate270(image_source.as_ref()),
            }
        }
        _ => {
            let cards::TiltSource::Picture { image, .. } = source;
            cards::TiltedImage::area_rotate(
                image.as_ref(),
                f32::from(whole_degrees),
                width_px,
                height_px,
            )
        }
    };
    let (pixels, _) = bgra.as_chunks_mut::<4>();
    for pixel in pixels {
        pixel.swap(0, 2);
    }
    let bytes = usize::try_from(bgra.width())
        .unwrap_or(usize::MAX)
        .saturating_mul(usize::try_from(bgra.height()).unwrap_or(usize::MAX))
        .saturating_mul(4);
    let image = Arc::new(RenderImage::new(smallvec![Frame::new(bgra)]));
    ROTATED_CACHE.with(|cache| {
        let (probation, probation_order, _, _) = &mut *cache.borrow_mut();
        let _ = probation.insert(key, (Arc::clone(&image), bytes));
        probation_order.push_back(key);
        while probation.len() > PROBATION_FRAMES
            || probation.values().map(|(_, bytes)| *bytes).sum::<usize>() > PROBATION_BYTES
        {
            let Some(oldest) = probation_order.pop_front() else {
                break;
            };
            let _ = probation.remove(&oldest);
        }
    });
    Some(image)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use image::{Rgba, RgbaImage};
    use mirrorworks::Shape;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::rotated;

    #[test]
    fn test_usage() {
        let source = cards::TiltSource::Picture {
            key: 12345,
            image: Arc::new(RgbaImage::from_pixel(146, 204, Rgba([10, 20, 30, 255]))),
        };
        let image = rotated(&source, 12, 146, 204).expect("picture rotates");
        assert_eq!(image.frame_count(), 1);
    }

    #[test]
    fn negative_degrees_reuse_the_equivalent_positive_frame() {
        let source = cards::TiltSource::Picture {
            key: 2222,
            image: Arc::new(RgbaImage::from_pixel(146, 204, Rgba([10, 20, 30, 255]))),
        };
        let negative = rotated(&source, -12, 146, 204).expect("negative angle");
        let positive = rotated(&source, 348, 146, 204).expect("positive angle");
        assert_eq!(negative.id, positive.id);
    }

    #[test]
    fn each_display_size_gets_its_own_frame() {
        let source = cards::TiltSource::Picture {
            key: 3333,
            image: Arc::new(RgbaImage::from_pixel(292, 408, Rgba([10, 20, 30, 255]))),
        };
        let small = rotated(&source, 45, 146, 204).expect("small frame");
        let large = rotated(&source, 45, 292, 408).expect("large frame");
        assert_ne!(small.id, large.id);
    }

    #[test]
    fn a_picture_source_rotates_from_memory() {
        let picture = cards::TiltSource::Picture {
            key: 12345,
            image: Arc::new(RgbaImage::from_pixel(20, 18, Rgba([10, 20, 30, 255]))),
        };
        let image = rotated(&picture, 90, 20, 18).expect("picture frame");
        assert_eq!(image.frame_count(), 1);
        let same = rotated(&picture, 90, 20, 18).expect("cached picture frame");
        assert_eq!(image.id, same.id);
    }

    #[test]
    fn frames_seen_once_are_evicted_by_newer_frames() {
        let picture = cards::TiltSource::Picture {
            key: 777_001,
            image: Arc::new(RgbaImage::from_pixel(24, 24, Rgba([10, 20, 30, 255]))),
        };
        let first = rotated(&picture, 10, 24, 24).expect("first frame");
        for angle in 11..51 {
            let _ = rotated(&picture, angle, 24, 24).expect("flood frame");
        }
        let again = rotated(&picture, 10, 24, 24).expect("frame again");
        assert_ne!(first.id, again.id);
    }

    #[test]
    fn frames_seen_twice_survive_a_flood_of_newer_frames() {
        let picture = cards::TiltSource::Picture {
            key: 777_002,
            image: Arc::new(RgbaImage::from_pixel(24, 24, Rgba([10, 20, 30, 255]))),
        };
        let first = rotated(&picture, 10, 24, 24).expect("first frame");
        let resting = rotated(&picture, 10, 24, 24).expect("resting frame");
        assert_eq!(first.id, resting.id);
        for angle in 11..51 {
            let _ = rotated(&picture, angle, 24, 24).expect("flood frame");
        }
        let again = rotated(&picture, 10, 24, 24).expect("frame again");
        assert_eq!(first.id, again.id);
    }

    #[test]
    fn twelve_degrees_stays_sharp_against_the_straight_card() {
        fn mean_absolute_difference(image: &RgbaImage) -> (u128, u128) {
            let (width, height) = image.dimensions();
            let mut total = 0_u64;
            let mut count = 0_u64;
            for y in 0..height {
                for x in 0..width {
                    let pixel = image.get_pixel(x, y);
                    let Rgba([_, _, _, alpha]) = *pixel;
                    if alpha < 250 {
                        continue;
                    }
                    if let Some(right_x) = x.checked_add(1)
                        && right_x < width
                    {
                        let right = image.get_pixel(right_x, y);
                        let Rgba([_, _, _, right_alpha]) = *right;
                        if right_alpha >= 250 {
                            for channel in 0..3 {
                                total = total.saturating_add(u64::from(
                                    pixel[channel].abs_diff(right[channel]),
                                ));
                                count = count.saturating_add(1);
                            }
                        }
                    }
                    if let Some(below_y) = y.checked_add(1)
                        && below_y < height
                    {
                        let below = image.get_pixel(x, below_y);
                        let Rgba([_, _, _, below_alpha]) = *below;
                        if below_alpha >= 250 {
                            for channel in 0..3 {
                                total = total.saturating_add(u64::from(
                                    pixel[channel].abs_diff(below[channel]),
                                ));
                                count = count.saturating_add(1);
                            }
                        }
                    }
                }
            }
            (u128::from(total), u128::from(count))
        }

        let card_source = {
            let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
            cards::CardPicture::try_from_card(&card, &cards::CardImageCache::offline())
                .expect("bears picture")
                .picture(Shape::Battlefield, 220)
                .expect("battlefield picture at twice the display size")
        };
        let straight = card_source.display_source(110, 86).expect("straight display source");
        let turned = rotated(&card_source, 12, 110, 86).expect("turned frame");
        let (box_width, box_height) = cards::TiltedImage::rotated_bounds(110.0, 86.0, 12.0);
        let turned_bytes = turned.as_bytes(0).expect("frame bytes");
        let (chunks, _) = turned_bytes.as_chunks::<4>();
        let mut turned_pixels = Vec::with_capacity(turned_bytes.len());
        for chunk in chunks {
            turned_pixels.extend_from_slice(&[chunk[2], chunk[1], chunk[0], chunk[3]]);
        }
        let turned_image = RgbaImage::from_raw(
            cards::TiltedImage::whole_number(box_width),
            cards::TiltedImage::whole_number(box_height),
            turned_pixels,
        )
        .expect("turned image");
        let (straight_total, straight_count) = mean_absolute_difference(&straight);
        let (turned_total, turned_count) = mean_absolute_difference(&turned_image);
        eprintln!(
            "MAD straight milli {} turned milli {}",
            straight_total * 1000 / straight_count.max(1),
            turned_total * 1000 / turned_count.max(1)
        );
        assert!(
            turned_total * straight_count * 100 >= straight_total * turned_count * 75,
            "turned MAD below 75% of straight MAD"
        );
    }
}
