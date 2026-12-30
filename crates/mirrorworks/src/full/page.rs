use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures};

pub struct Page;

#[atomic_delegates]
impl Page {
    pub fn svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn mana_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn set_symbol_svg(pictures: &Pictures) -> String {}
    pub fn plate_svg(face: &CardFace) -> String {}
    pub fn credits_svg(face: &CardFace) -> String {}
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
    }
}
