use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures, TextLine};

pub struct Page;

#[atomic_delegates]
impl Page {
    pub fn svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {}
    pub fn art_svg(
        face: &CardFace,
        pictures: &Pictures,
        device_size: Option<(u32, u32)>,
    ) -> String {
    }
    pub fn mana_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn set_symbol_svg(pictures: &Pictures) -> (String, f32) {}
    pub fn plate_svg(face: &CardFace) -> String {}
    pub fn text_box_svg(
        face: &CardFace,
        pictures: &Pictures,
        fill: &str,
        lines: &[TextLine],
    ) -> String {
    }
    pub fn credits_svg(face: &CardFace) -> String {}
    pub fn bar_svg(face: &CardFace, y: f32, height: f32, clip_id: &str) -> String {}
    pub fn field_path() -> String {}
    pub fn bar_text_svg(
        words: &str,
        base_size: f32,
        stretch: f32,
        base_spacing: f32,
        available_width: f32,
        centre_y: f32,
        fill: &str,
        strike: &str,
        pictures: &Pictures,
    ) -> String {
    }
    pub fn fit_text_size(
        text: &str,
        base_size: f32,
        weight: u16,
        family: &str,
        word_spacing: f32,
        available_width: f32,
        pictures: &Pictures,
    ) -> f32 {
    }
}

#[atomic_delegates]
impl Page {
    pub(crate) fn parse_view_box(header: &str) -> (f32, f32) {}
}

#[cfg(test)]
mod tests {
    use crate::{CardFace, Change, Credits, Frame, Pictures, TextLine};

    use super::Page;

    #[test]
    fn test_usage() {
        let face = CardFace {
            name: "Colossal Dreadmaw".to_owned(),
            frame: Frame::Green,
            mana_cost: vec!["4".to_owned(), "G".to_owned()],
            type_line: TextLine {
                words: "Creature \u{2014} Dinosaur".to_owned(),
                change: Change::Printed,
            },
            rules_text: vec![TextLine {
                words: "Trample".to_owned(),
                change: Change::Printed,
            }],
            flavor_text: None,
            power_toughness: Some(TextLine {
                words: "6/6".to_owned(),
                change: Change::Printed,
            }),
            badges: Vec::new(),
            counters: Vec::new(),
            is_tapped: false,
            credits: Some(Credits {
                rarity: Some('C'),
                collector_number: "1".to_owned(),
                set_code: "TST".to_owned(),
                artist: "A. Maker".to_owned(),
                year: 2026,
            }),
        };
        let dir =
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/assets/symbols"));
        let pictures = Pictures {
            mana_symbols_dir: dir,
            ..Pictures::default()
        };
        let svg = Page::svg(&face, &pictures, None);
        assert!(svg.contains("viewBox=\"0 0 744 1040\""));
        assert!(svg.contains("#2f7a4d"));
        assert!(svg.contains("Colossal Dreadmaw"));
        assert!(svg.contains("6/6"));
        assert!(svg.contains("A. Maker"));
        assert!(svg.contains("Wizards of the Coast"));
        assert!(svg.contains("card-noise:"));
        assert!(Page::mana_svg(&face, &pictures).contains("<g"));
        assert!(Page::plate_svg(&face).contains("6/6"));
        assert!(Page::credits_svg(&face).contains("TST"));
        assert!(Page::art_svg(&face, &pictures, None).contains("<rect"));
        assert!(Page::credits_svg(&face).contains("C 1"));
        let mut plain = face.clone();
        plain.credits = Some(Credits {
            rarity: None,
            collector_number: String::new(),
            set_code: "TST".to_owned(),
            artist: String::new(),
            year: 2026,
        });
        assert!(
            Page::credits_svg(&plain).contains("TST")
                && Page::credits_svg(&plain).contains("EN</text>")
        );
        let mut no_credits = face.clone();
        no_credits.credits = None;
        assert_eq!(Page::credits_svg(&no_credits), "");
        let long_size = Page::fit_text_size(
            "Our Market Research Shows That Players Like Really Long Card Names",
            42.0,
            700,
            "Alegreya",
            2.5,
            300.0,
            &pictures,
        );
        assert!((4.0..42.0).contains(&long_size));
        let short_size =
            Page::fit_text_size("Island", 42.0, 700, "Alegreya", 2.5, 300.0, &pictures);
        assert_eq!(short_size, 42.0);
        let bar = Page::bar_svg(&face, 45.0, 69.0, "title-clip");
        assert!(bar.contains("title-clip"));
        assert!(bar.contains("url(#bar-grad)"));
        let (set_markup, set_width) = Page::set_symbol_svg(&pictures);
        assert_eq!(set_markup, "");
        assert_eq!(set_width, 0.0);
        assert!(Page::field_path().contains("0 0 1") && Page::field_path().contains("62"));
        let bar_text = Page::bar_text_svg(
            "Creature", 35.0, 1.08, 3.0, 500.0, 614.5, "#1a1616", "none", &pictures,
        );
        assert!(bar_text.contains("Creature"));
        assert!(bar_text.contains("scale(1 1.08)"));
    }

    #[test]
    fn credits_lines_align_and_artist_follows_en() {
        let face = CardFace {
            name: "Colossal Dreadmaw".to_owned(),
            frame: Frame::Green,
            mana_cost: Vec::new(),
            type_line: TextLine {
                words: "Creature".to_owned(),
                change: Change::Printed,
            },
            rules_text: Vec::new(),
            flavor_text: None,
            power_toughness: None,
            badges: Vec::new(),
            counters: Vec::new(),
            is_tapped: false,
            credits: Some(Credits {
                rarity: Some('C'),
                collector_number: "0646".to_owned(),
                set_code: "j25".to_owned(),
                artist: "Jesper Ejsing".to_owned(),
                year: 2024,
            }),
        };
        let pictures = Pictures::default();
        let options = CardFace::svg_options(&pictures, None);
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"744\" height=\"1040\" viewBox=\"0 0 744 1040\"><rect width=\"744\" height=\"1040\" fill=\"#000000\"/>{}</svg>",
            Page::credits_svg(&face)
        );
        let tree = usvg::Tree::from_str(&svg, &options).expect("credits svg parses");
        let mut pixmap = tiny_skia::Pixmap::new(744, 1040).expect("pixmap");
        resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut pixmap.as_mut(),
        );
        let data = pixmap.data();
        let ink_at = |x: usize, y: usize| {
            let i = (y * 744 + x) * 4;
            let channel = |offset: usize| data.get(i + offset).copied().unwrap_or(0);
            channel(0) > 150 && channel(1) > 150 && channel(2) > 150
        };
        let mut bands: Vec<(usize, usize)> = Vec::new();
        for y in (0..1040).filter(|&y| (0..744).any(|x| ink_at(x, y))) {
            match bands.last_mut() {
                Some((_, bottom)) if y <= *bottom + 4 => *bottom = y,
                _ => bands.push((y, y)),
            }
        }
        assert_eq!(bands.len(), 2, "two credits lines plus copyright band");
        let left_edge = |band: (usize, usize)| {
            let (top, bottom) = band;
            (0..744).find(|&x| (top..=bottom).any(|yy| ink_at(x, yy))).expect("band has ink")
        };
        let first_left = left_edge(bands.first().copied().expect("first band"));
        let second_left = left_edge(bands.get(1).copied().expect("second band"));
        assert!(
            first_left.abs_diff(second_left) <= 2,
            "lines start together: {first_left} vs {second_left}"
        );
        assert!(
            (47..=51).contains(&first_left),
            "left edge at x48: {first_left}"
        );
        let band = bands.get(1).copied().expect("second band");
        let (band_top, band_bottom) = band;
        let column_ink = |x: usize| (band_top..=band_bottom).any(|yy| ink_at(x, yy));
        let mut widest = (0_usize, 0_usize, 0_usize);
        let mut run_start = None;
        for x in 120..=160_usize {
            if column_ink(x) {
                if let Some(start) = run_start.take() {
                    let width = x - start;
                    let (best_width, _, _) = widest;
                    if width > best_width {
                        widest = (width, start, x);
                    }
                }
            } else if run_start.is_none() {
                run_start = Some(x);
            }
        }
        let (gap_width, _, artist_start) = widest;
        assert!(
            (8..=14).contains(&gap_width),
            "about 10 units between EN and the artist, gap is {gap_width}"
        );
        assert!(
            (137..=141).contains(&artist_start),
            "artist starts where the mock-up puts it (139): {artist_start}"
        );
        let artist_end = (artist_start..400).rev().find(|&x| column_ink(x)).expect("artist ink");
        let artist_width = artist_end + 1 - artist_start;
        assert!(
            (105..=118).contains(&artist_width),
            "artist in small capitals is wider than plain text: {artist_width}"
        );
    }
}
