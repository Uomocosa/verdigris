use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use image::RgbaImage;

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
    pub fn printed(words: &str) -> TextLine {
        TextLine {
            words: words.to_owned(),
            change: Change::Printed,
        }
    }

    #[must_use]
    pub const fn changed_color(change: Change) -> &'static str {
        match change {
            Change::Gained | Change::Raised => crate::constants::GAINED_TEXT,
            Change::Lost | Change::Lowered => crate::constants::LOST_TEXT,
            Change::Printed => crate::constants::INK,
        }
    }
}

/// Draws `face` as `shape` at `width_px` pixels wide; height follows the shape's units.
///
/// The returned [`RgbaImage`] holds premultiplied-alpha pixels, exactly as
/// `tiny-skia` writes them into its pixmap and as `crates/ui` has always copied
/// them: a half-transparent pixel's colour channels are already scaled by its
/// alpha. Callers that need straight alpha must un-premultiply.
#[atomic_delegates]
impl CardFace {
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
}

#[atomic_delegates]
impl CardFace {
    pub(crate) fn svg(&self, shape: Shape, pictures: &Pictures) -> String {}

    pub(crate) fn font_database() -> &'static Arc<fontdb::Database> {}

    pub(crate) fn svg_options(pictures: &Pictures) -> usvg::Options<'static> {}

    #[must_use]
    pub fn escape_text(text: &str) -> String {}

    #[must_use]
    pub fn measure_text(
        text: &str,
        size: f32,
        weight: u16,
        family: &str,
        options: &usvg::Options,
    ) -> Option<(f32, f32)> {
    }

    pub(crate) fn noise_texture(
        width: f32,
        height: f32,
        frequency_x: f32,
        frequency_y: f32,
        seed: u32,
        opacity: f32,
    ) -> String {
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use image::Rgba;

    use crate::{Badge, CardFace, Change, Counter, Credits, Frame, Pictures, Shape};

    fn dreadmaw() -> CardFace {
        CardFace {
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
                collector_number: "1".to_owned(),
                set_code: "TST".to_owned(),
                artist: "A. Maker".to_owned(),
                year: 2026,
            }),
        }
    }

    fn pictures() -> Pictures {
        Pictures {
            mana_symbols_dir: std::path::PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../ui/assets/symbols"
            )),
            ..Pictures::default()
        }
    }

    #[test]
    fn test_usage() {
        let face = dreadmaw();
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
        buffed.power_toughness = Some(crate::TextLine {
            words: "7/7".to_owned(),
            change: Change::Raised,
        });
        assert_ne!(
            face.picture_key(Shape::Battlefield, 140, &pictures),
            buffed.picture_key(Shape::Battlefield, 140, &pictures)
        );
        assert_eq!(CardFace::escape_text("<a&b>"), "&lt;a&amp;b&gt;");
    }

    fn render_svg(svg: &str, width: u32, height: u32, pictures: &Pictures) -> image::RgbaImage {
        let options = CardFace::svg_options(pictures);
        let tree = usvg::Tree::from_str(svg, &options).expect("svg parses");
        let mut pixmap = tiny_skia::Pixmap::new(width, height).expect("pixmap");
        resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut pixmap.as_mut(),
        );
        image::RgbaImage::from_raw(width, height, pixmap.data().to_vec()).expect("image")
    }

    fn differing_pixels(first: &image::RgbaImage, second: &image::RgbaImage) -> usize {
        first.pixels().zip(second.pixels()).filter(|(a, b)| a != b).count()
    }

    fn weight_svg(weight: u16, variation_only: bool) -> String {
        let variation = if variation_only {
            format!(" font-variation-settings=\"'wght' {weight}\"")
        } else {
            String::new()
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"60\" viewBox=\"0 0 640 60\"><rect width=\"640\" height=\"60\" fill=\"#ffffff\"/><text x=\"10\" y=\"30\" font-family=\"Alegreya\" font-size=\"42\" font-weight=\"{weight}\"{variation} fill=\"#000000\" dominant-baseline=\"central\">Colossal Dreadmaw</text></svg>"
        )
    }

    #[test]
    fn font_weights_differ_through_resvg() {
        let pictures = pictures();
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

    #[test]
    fn draw_times_with_and_without_noise_texture() {
        let face = dreadmaw();
        let pictures = pictures();
        for (shape, width) in [(Shape::Full, 300_u32), (Shape::Battlefield, 161_u32)] {
            let started = std::time::Instant::now();
            let drawn = face.draw(shape, width, &pictures).expect("drawn");
            let with_noise = started.elapsed();
            assert_eq!(drawn.width(), width);
            let svg = face.svg(shape, &pictures);
            let without = strip_noise_rect(&svg);
            let height = drawn.height();
            let started = std::time::Instant::now();
            let (unit_w, unit_h) = shape.units();
            let options = CardFace::svg_options(&pictures);
            let tree = usvg::Tree::from_str(&without, &options).expect("plain svg");
            let mut pixmap = tiny_skia::Pixmap::new(width, height).expect("pixmap");
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(
                    f32::from(u16::try_from(width).unwrap_or(u16::MAX)) / unit_w,
                    f32::from(u16::try_from(height).unwrap_or(u16::MAX)) / unit_h,
                ),
                &mut pixmap.as_mut(),
            );
            let without_noise = started.elapsed();
            eprintln!(
                "{shape:?} at {width}px: whole draw {with_noise:?}, render without noise rect {without_noise:?}"
            );
        }
    }

    fn strip_noise_rect(svg: &str) -> String {
        svg.find("filter=\"url(#card-noise)\"").map_or_else(
            || svg.to_owned(),
            |at| {
                let start = svg.get(..at).unwrap_or("").rfind("<rect").unwrap_or(at);
                let end = svg
                    .get(at..)
                    .unwrap_or("")
                    .find("/>")
                    .map_or(at, |offset| at.saturating_add(offset).saturating_add(2));
                let mut out = String::from(svg.get(..start).unwrap_or(""));
                out.push_str(svg.get(end..).unwrap_or(""));
                out
            },
        )
    }

    fn made_up_art_jpeg() -> Vec<u8> {
        let mut img = image::RgbaImage::new(200, 140);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            let red = u8::try_from(x.saturating_mul(255) / 200).unwrap_or(255);
            let green = u8::try_from(y.saturating_mul(200) / 140).unwrap_or(200);
            *pixel = image::Rgba([red, green, 90, 255]);
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode_image(&img).expect("jpeg");
        bytes.into_inner()
    }

    #[test]
    fn writes_shots_when_asked() {
        let Some(dir) = std::env::var_os("MIRRORWORKS_SHOTS_DIR") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("shots dir");
        let mut face = dreadmaw();
        face.badges = vec![Badge::Trample, Badge::Flying];
        face.rules_text = vec![CardFace::printed(
            "Trample. Made-up rules text with a {G} symbol.",
        )];
        let mut pictures = pictures();
        pictures.art_jpeg = Some(Arc::new(made_up_art_jpeg()));
        let battlefield = face.draw(Shape::Battlefield, 161, &pictures).expect("battlefield");
        write_png(&dir.join("battlefield.png"), &battlefield);
        let full = face.draw(Shape::Full, 300, &pictures).expect("full");
        write_png(&dir.join("full.png"), &full);
        let mut rows = image::RgbaImage::new(640, 240);
        for (row, weight) in [400_u16, 700, 800].iter().enumerate() {
            let tile = render_svg(&weight_svg(*weight, false), 640, 60, &pictures);
            let y0 = u32::try_from(row * 60).unwrap_or(0);
            for y in 0..60_u32 {
                for x in 0..640_u32 {
                    rows.put_pixel(x, y0.saturating_add(y), *tile.get_pixel(x, y));
                }
            }
        }
        let variation = render_svg(&weight_svg(800, true), 640, 60, &pictures);
        for y in 0..60_u32 {
            for x in 0..640_u32 {
                rows.put_pixel(x, 180_u32.saturating_add(y), *variation.get_pixel(x, y));
            }
        }
        write_png(&dir.join("weights.png"), &rows);
    }

    fn write_png(path: &std::path::Path, img: &image::RgbaImage) {
        let (width, height) = img.dimensions();
        let mut raw = Vec::new();
        for row in img.rows() {
            raw.push(0_u8);
            for pixel in row {
                raw.extend_from_slice(&pixel.0);
            }
        }
        let mut idat = vec![0x78_u8, 0x01];
        let mut offset = 0_usize;
        let mut adler_a = 1_u32;
        let mut adler_b = 0_u32;
        while offset < raw.len() {
            let take = raw.len().saturating_sub(offset).min(65535);
            let last = offset.saturating_add(take) >= raw.len();
            idat.push(u8::from(last));
            let len = u16::try_from(take).unwrap_or(u16::MAX);
            idat.extend_from_slice(&len.to_le_bytes());
            idat.extend_from_slice(&(!len).to_le_bytes());
            let block = raw.get(offset..offset.saturating_add(take)).unwrap_or(&[]);
            idat.extend_from_slice(block);
            for byte in block {
                adler_a = adler_a.saturating_add(u32::from(*byte)) % 65521;
                adler_b = adler_b.saturating_add(adler_a) % 65521;
            }
            offset = offset.saturating_add(take);
        }
        idat.extend_from_slice(&(adler_b << 16 | adler_a).to_be_bytes());
        let mut png = vec![0x89_u8, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&width.to_be_bytes());
        ihdr.extend_from_slice(&height.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        append_chunk(&mut png, *b"IHDR", &ihdr);
        append_chunk(&mut png, *b"IDAT", &idat);
        append_chunk(&mut png, *b"IEND", &[]);
        std::fs::write(path, png).expect("png written");
    }

    fn append_chunk(png: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
        let len = u32::try_from(data.len()).unwrap_or(u32::MAX);
        png.extend_from_slice(&len.to_be_bytes());
        png.extend_from_slice(&kind);
        png.extend_from_slice(data);
        let mut crc = 0xffff_ffff_u32;
        for byte in kind.iter().chain(data) {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        png.extend_from_slice(&(crc ^ 0xffff_ffff).to_be_bytes());
    }
}
