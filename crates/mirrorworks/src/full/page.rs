use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures, TextLine};

pub struct Page;

#[atomic_delegates]
impl Page {
    pub fn svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {}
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
        let svg = Page::svg(&face, &pictures);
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
        assert!(Page::art_svg(&face, &pictures).contains("<rect"));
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
}
