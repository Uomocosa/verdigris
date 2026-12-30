use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use image::RgbaImage;

use crate::battlefield;
use crate::constants;
use crate::full;
use crate::{Badge, Change, Counter, Credits, Frame, Pictures, Shape, TextLine};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFace {
    pub name: String,
    pub frame: Frame,
    pub mana_cost: Vec<String>,
    pub type_line: TextLine,
    pub rules_text: Vec<TextLine>,
    pub flavor_text: Option<String>,
    pub power_toughness: Option<TextLine>,
    pub badges: Vec<Badge>,
    pub counters: Vec<Counter>,
    pub is_tapped: bool,
    pub credits: Option<Credits>,
}

impl CardFace {
    #[must_use]
    pub const fn changed_color(change: Change) -> &'static str {
        match change {
            Change::Gained | Change::Raised => constants::GAINED_TEXT,
            Change::Lost | Change::Lowered => constants::LOST_TEXT,
            Change::Printed => constants::INK,
        }
    }
}

#[atomic_delegates]
impl CardFace {
    #[must_use]
    pub fn printed(words: &str) -> TextLine {}

    #[must_use]
    pub fn draw(&self, shape: Shape, width_px: u32, pictures: &Pictures) -> Option<RgbaImage> {}

    #[must_use]
    pub fn cached_picture(
        &self,
        shape: Shape,
        width_px: u32,
        pictures: &Pictures,
    ) -> Option<Arc<RgbaImage>> {
    }

    #[must_use]
    pub fn picture_key(&self, shape: Shape, width_px: u32, pictures: &Pictures) -> u64 {}

    #[must_use]
    pub fn measure_text(
        text: &str,
        size: f32,
        weight: u16,
        family: &str,
        options: &usvg::Options,
    ) -> Option<(f32, f32)> {
    }

    #[must_use]
    pub fn measure_styled_text(
        text: &str,
        size: f32,
        weight: u16,
        family: &str,
        style: &str,
        letter_spacing: f32,
        options: &usvg::Options,
    ) -> Option<(f32, f32)> {
    }
}

#[rustfmt::skip]
impl CardFace {
    #[must_use]
    pub fn escape_text(text: &str) -> String { text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
}

impl CardFace {
    pub(crate) fn svg(&self, shape: Shape, pictures: &Pictures) -> String {
        match shape {
            Shape::Battlefield => battlefield::Tile::svg(self, pictures),
            Shape::Full => full::Page::svg(self, pictures),
        }
    }
}

#[atomic_delegates]
impl CardFace {
    pub(crate) fn font_database() -> &'static Arc<fontdb::Database> {}

    pub(crate) fn svg_options(pictures: &Pictures) -> usvg::Options<'static> {}

    pub(crate) fn noise_texture(
        width: f32,
        height: f32,
        frequency_x: f32,
        frequency_y: f32,
        seed: u32,
        opacity: f32,
    ) -> String {
    }

    pub(crate) fn noise_tile(href: &str) -> Option<Arc<Vec<u8>>> {}
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use image::Rgba;

    use crate::{Badge, CardFace, Change, Counter, Credits, Frame, Pictures, Shape, TextLine};

    #[test]
    fn test_usage() {
        let dreadmaw = || CardFace {
            name: "Colossal Dreadmaw".to_owned(),
            frame: Frame::Green,
            mana_cost: vec!["4".to_owned(), "G".to_owned()],
            type_line: CardFace::printed("Creature \u{2014} Dinosaur"),
            rules_text: vec![CardFace::printed("Trample")],
            flavor_text: Some("It is enormous.".to_owned()),
            power_toughness: Some(CardFace::printed("6/6")),
            badges: vec![Badge::Trample],
            counters: vec![Counter {
                label: "+1/+1".to_owned(),
                amount: 1,
            }],
            is_tapped: false,
            credits: Some(Credits {
                rarity: Some('C'),
                collector_number: "1".to_owned(),
                set_code: "TST".to_owned(),
                artist: "A. Maker".to_owned(),
                year: 2026,
            }),
        };

        let face = dreadmaw();
        let pictures = || Pictures {
            mana_symbols_dir: std::path::PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../ui/assets/symbols"
            )),
            ..Pictures::default()
        };

        let pictures = pictures();
        let battlefield = face.draw(Shape::Battlefield, 161, &pictures).expect("battlefield tile");
        assert_eq!(battlefield.dimensions(), (161, 127));
        let Rgba([_, _, _, corner]) = *battlefield.get_pixel(0, 0);
        assert_eq!(corner, 0);
        let Rgba([_, _, _, centre]) = *battlefield.get_pixel(80, 63);
        assert_eq!(centre, 255);
        let full = face.draw(Shape::Full, 300, &pictures).expect("full card");
        assert_eq!(full.dimensions(), (300, 419));
        let first = face.cached_picture(Shape::Full, 300, &pictures).expect("cached full");
        let cached = face.cached_picture(Shape::Full, 300, &pictures).expect("cached again");
        assert!(Arc::ptr_eq(&first, &cached));
        let other = face.cached_picture(Shape::Full, 301, &pictures).expect("other size");
        assert!(!Arc::ptr_eq(&first, &other));
        assert_ne!(face.picture_key(Shape::Full, 300, &pictures), 0);
        let mut buffed = dreadmaw();
        buffed.power_toughness = Some(TextLine {
            words: "7/7".to_owned(),
            change: Change::Raised,
        });
        assert_ne!(
            face.picture_key(Shape::Battlefield, 140, &pictures),
            buffed.picture_key(Shape::Battlefield, 140, &pictures)
        );
        let battlefield_svg = face.svg(Shape::Battlefield, &pictures);
        assert!(battlefield_svg.contains("<pattern"));
        assert!(!battlefield_svg.contains("feTurbulence"));
        let tile = CardFace::noise_tile("card-noise:4:1036831949:1036831949")
            .expect("green battlefield noise tile");
        let tile_again =
            CardFace::noise_tile("card-noise:4:1036831949:1036831949").expect("cached noise tile");
        assert!(Arc::ptr_eq(&tile, &tile_again));
        for href in [
            "card-noise:9:1002740646:1024416809",
            "card-noise:4:1033476506:1033476506",
        ] {
            let tile = CardFace::noise_tile(href).expect("white noise tile");
            let pixmap = tiny_skia::Pixmap::decode_png(&tile).expect("noise tile decodes");
            let mut alphas = Vec::new();
            let (pixels, _) = pixmap.data().as_chunks::<4>();
            for &[red, green, blue, alpha] in pixels {
                if alpha > 0 {
                    let straight = |channel: u8| (u16::from(channel) * 255) / u16::from(alpha);
                    let (red, green, blue) = (straight(red), straight(green), straight(blue));
                    assert!(
                        red >= 250 && green >= 250 && blue >= 250,
                        "{href} pixel is white noise, got straight ({red}, {green}, {blue}, {alpha})"
                    );
                }
                alphas.push(alpha);
            }
            assert!(
                !alphas.is_empty() && alphas.iter().any(|&alpha| alpha > 0),
                "{href} has ink"
            );
            assert!(
                alphas.iter().min() != alphas.iter().max(),
                "{href} alpha varies across the tile"
            );
        }
        assert_eq!(CardFace::escape_text("<a&b>"), "&lt;a&amp;b&gt;");
    }

    #[test]
    fn font_weights_differ_through_resvg() {
        let render_svg = |svg: &str, width: u32, height: u32, pictures: &Pictures| {
            let options = CardFace::svg_options(pictures);
            let tree = usvg::Tree::from_str(svg, &options).expect("svg parses");
            let mut pixmap = tiny_skia::Pixmap::new(width, height).expect("pixmap");
            resvg::render(
                &tree,
                tiny_skia::Transform::identity(),
                &mut pixmap.as_mut(),
            );
            image::RgbaImage::from_raw(width, height, pixmap.data().to_vec()).expect("image")
        };
        let differing_pixels = |first: &image::RgbaImage, second: &image::RgbaImage| {
            first.pixels().zip(second.pixels()).filter(|(a, b)| a != b).count()
        };
        let weight_svg = |weight: u16, variation_only: bool| {
            let variation = if variation_only {
                format!(" font-variation-settings=\"'wght' {weight}\"")
            } else {
                String::new()
            };
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"60\" viewBox=\"0 0 640 60\"><rect width=\"640\" height=\"60\" fill=\"#ffffff\"/><text x=\"10\" y=\"30\" font-family=\"Alegreya\" font-size=\"42\" font-weight=\"{weight}\"{variation} fill=\"#000000\" dominant-baseline=\"central\">Colossal Dreadmaw</text></svg>"
            )
        };

        let pictures = Pictures {
            mana_symbols_dir: std::path::PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../ui/assets/symbols"
            )),
            ..Pictures::default()
        };

        let light = render_svg(&weight_svg(400, false), 640, 60, &pictures);
        let bold = render_svg(&weight_svg(700, false), 640, 60, &pictures);
        let heavy = render_svg(&weight_svg(800, false), 640, 60, &pictures);
        let variation_heavy = render_svg(&weight_svg(800, true), 640, 60, &pictures);
        assert!(
            differing_pixels(&light, &bold) > 100,
            "400 vs 700 by font-weight"
        );
        assert!(
            differing_pixels(&bold, &heavy) > 100,
            "700 vs 800 by font-weight"
        );
        assert!(
            differing_pixels(&variation_heavy, &bold) > 100,
            "font-variation-settings wght also moves the axis"
        );
    }
}
