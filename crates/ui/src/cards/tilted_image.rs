use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderImage, RenderOnce, Window};
use image::RgbaImage;

use crate::cards;

pub type RotatedFrameKey = (cards::TiltSourceKey, i32, u32, u32);

#[derive(IntoElement)]
pub struct TiltedImage {
    pub source: cards::TiltSource,
    pub degrees: f32,
    pub width: f32,
    pub height: f32,
}

#[atomic_delegates]
impl RenderOnce for TiltedImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl TiltedImage {
    #[must_use]
    pub fn rotated(
        source: &cards::TiltSource,
        degrees: i32,
        width_px: u32,
        height_px: u32,
    ) -> Option<Arc<RenderImage>> {
    }

    #[must_use]
    pub fn shadow_source(
        source: &cards::TiltSource,
        width: f32,
        playable: bool,
    ) -> Option<cards::TiltSource> {
    }
}

#[atomic_delegates]
impl TiltedImage {
    #[must_use]
    pub(crate) fn shadow_blur(
        alpha: &[f32],
        width: usize,
        height: usize,
        radius: usize,
    ) -> Vec<f32> {
    }

    #[must_use]
    pub(crate) fn shadow_canvas(
        source_image: &RgbaImage,
        playable: bool,
    ) -> Option<Arc<RgbaImage>> {
    }

    pub(crate) fn whole_number(value: f32) -> u32 {}

    pub(crate) fn fixed_point_index(value: f32) -> u32 {}

    pub(crate) fn blend_opaque(
        horizontal: u32,
        vertical: u32,
        top_left: image::Rgba<u8>,
        top_right: image::Rgba<u8>,
        bottom_left: image::Rgba<u8>,
        bottom_right: image::Rgba<u8>,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn blend_premultiplied(
        right_weight: f32,
        bottom_weight: f32,
        top_left: image::Rgba<u8>,
        top_right: image::Rgba<u8>,
        bottom_left: image::Rgba<u8>,
        bottom_right: image::Rgba<u8>,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn area_rotate(
        source: &RgbaImage,
        degrees: f32,
        width_px: u32,
        height_px: u32,
    ) -> RgbaImage {
    }

    pub(crate) fn bilinear_pixel(
        source: &RgbaImage,
        source_x: f32,
        source_y: f32,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn rotated_bounds(width: f32, height: f32, degrees: f32) -> (f32, f32) {}
}

#[rustfmt::skip]
impl TiltedImage {
    pub(crate) fn whole_degrees(degrees: f32) -> i32 { degrees.round().to_string().parse().unwrap_or(0) }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use gpui::{App, IntoElement as _};
    use image::RgbaImage;
    use lele_preview_core::scene::Kind;
    use mirrorworks::Shape;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::layout::HAND_CARD_HEIGHT_DESIGN as HAND_CARD_HEIGHT;
    use crate::testing::{self, PreviewCard, PreviewElement};
    use crate::views::CARD_ASPECT;

    use super::TiltedImage;

    #[test]
    fn tilted_image_ui_png_preview() {
        let config = testing::preview_config(1280, 520);
        let height = HAND_CARD_HEIGHT;
        let width = HAND_CARD_HEIGHT * CARD_ASPECT;
        let cases = [
            (0.0_f32, "0_degrees"),
            (-12.0_f32, "minus_12_degrees"),
            (12.0_f32, "plus_12_degrees"),
            (45.0_f32, "45_degrees"),
            (90.0_f32, "90_degrees"),
        ];
        let elements: Vec<PreviewElement> = cases
            .into_iter()
            .map(|(degrees, label)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    TiltedImage {
                        source: {
                            let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
                            cards::CardPicture::try_from_card(
                                &card,
                                &cards::CardImageCache::offline(),
                            )
                            .expect("bears picture")
                            .picture(Shape::Full, 292)
                            .expect("full picture")
                        },
                        degrees,
                        width,
                        height,
                    }
                    .into_any_element()
                }),
            })
            .collect();
        let scene = testing::preview_scene("tilted_image", Kind::Component, elements);
        scene.run(&config).expect("tilted image PNG previews");
    }

    #[test]
    fn rotating_a_drawn_picture_by_45_degrees() {
        let source = {
            let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
            cards::CardPicture::try_from_card(&card, &cards::CardImageCache::offline())
                .expect("bears picture")
                .picture(Shape::Full, 292)
                .expect("full picture")
        };
        let started = Instant::now();
        let image = TiltedImage::rotated(&source, 45, 292, 408).expect("picture rotates");
        let rotate = started.elapsed();
        assert_eq!(image.frame_count(), 1);
        eprintln!("45-degree rotate of a drawn full picture at 292x408: {rotate:?}");
        let again = TiltedImage::rotated(&source, 45, 292, 408).expect("cached frame");
        assert_eq!(image.id, again.id);
    }

    #[test]
    fn tilt_ui_png_preview() {
        use verdigris_rule_engine::testing::COLOSSAL_DREADMAW;

        use crate::cards::BattlefieldCard;
        use crate::layout;
        use crate::layout::HAND_HOVER_SCALE as HAND_FAN_HOVER_SCALE;

        let config = testing::preview_config(800, 400);
        let height = HAND_CARD_HEIGHT;
        let width = HAND_CARD_HEIGHT * CARD_ASPECT;
        let mut elements: Vec<PreviewElement> = [0.0_f32, 6.0, 12.0]
            .into_iter()
            .map(|degrees| PreviewElement {
                label: format!("hand_{degrees:.0}_degrees"),
                build: Box::new(move |_cx: &mut App| {
                    let card = PreviewCard::new((COLOSSAL_DREADMAW.definition)()).build();
                    let source =
                        cards::CardPicture::try_from_card(&card, &cards::CardImageCache::offline())
                            .expect("dreadmaw picture")
                            .picture(
                                Shape::Full,
                                TiltedImage::whole_number(width * HAND_FAN_HOVER_SCALE),
                            )
                            .expect("full picture");
                    TiltedImage {
                        source,
                        degrees,
                        width,
                        height,
                    }
                    .into_any_element()
                }),
            })
            .collect();
        for (label, tapped) in [
            ("battlefield_straight", false),
            ("battlefield_12_degrees", true),
        ] {
            elements.push(PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let mut builder = PreviewCard::new((COLOSSAL_DREADMAW.definition)());
                    if tapped {
                        builder = builder.tapped();
                    }
                    let tile_width = layout::FIELD_CARD_WIDTH;
                    BattlefieldCard {
                        card: builder.build(),
                        width: tile_width,
                        height: BattlefieldCard::height_for(tile_width),
                        on_click: None,
                    }
                    .into_any_element()
                }),
            });
        }
        let scene = testing::preview_scene("tilt", Kind::Component, elements);
        scene.run(&config).expect("tilt PNG previews");
    }

    #[test]
    fn test_usage() {
        let view = TiltedImage {
            source: cards::TiltSource::Picture {
                key: 7,
                image: Arc::new(RgbaImage::from_pixel(4, 5, image::Rgba([1, 2, 3, 255]))),
            },
            degrees: 12.0,
            width: HAND_CARD_HEIGHT * CARD_ASPECT,
            height: HAND_CARD_HEIGHT,
        };
        assert_eq!(view.degrees, 12.0);
    }
}
