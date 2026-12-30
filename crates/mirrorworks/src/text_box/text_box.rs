use atomic_delegate_macros::atomic_delegates;

use crate::text_box::Rectangle;
use crate::{CardFace, Pictures, TextLine};

pub struct TextBox;

#[atomic_delegates]
impl TextBox {
    pub fn svg(
        face: &CardFace,
        pictures: &Pictures,
        rectangle: Rectangle,
        fill: &str,
        lines: &[TextLine],
    ) -> String {
    }

    pub fn paragraph_svg(
        pictures: &Pictures,
        options: &usvg::Options,
        rectangle: Rectangle,
        paragraph: &TextLine,
        is_flavor: bool,
        size: f32,
        inner_width: f32,
        top: f32,
    ) -> (Vec<String>, f32) {
    }

    pub fn pieces_of(word: &str) -> Vec<(bool, String)> {}

    pub fn piece_width(piece: &str, is_symbol: bool, size: f32, options: &usvg::Options) -> f32 {}
}

#[cfg(test)]
mod tests {
    use crate::text_box::Rectangle;
    use crate::{CardFace, Change, Frame, Pictures, TextLine};

    use super::TextBox;

    fn face() -> CardFace {
        CardFace {
            name: "Test".to_owned(),
            frame: Frame::Green,
            mana_cost: Vec::new(),
            type_line: TextLine {
                words: "Creature".to_owned(),
                change: Change::Printed,
            },
            rules_text: Vec::new(),
            flavor_text: Some("A made-up flavour line.".to_owned()),
            power_toughness: None,
            badges: Vec::new(),
            counters: Vec::new(),
            is_tapped: false,
            credits: None,
        }
    }

    #[test]
    fn test_usage() {
        let lines = vec![
            TextLine {
                words: "Trample {G}".to_owned(),
                change: Change::Printed,
            },
            TextLine {
                words: "Gained words here".to_owned(),
                change: Change::Gained,
            },
            TextLine {
                words: "Lost words here".to_owned(),
                change: Change::Lost,
            },
        ];
        let dir =
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/assets/symbols"));
        let pictures = Pictures {
            mana_symbols_dir: dir,
            ..Pictures::default()
        };
        let svg = TextBox::svg(
            &face(),
            &pictures,
            Rectangle {
                x: 56.0,
                y: 651.0,
                width: 632.0,
                height: 310.0,
            },
            "#dbe8e0",
            &lines,
        );
        assert!(svg.contains("#dbe8e0"));
        assert!(svg.contains("Trample"));
        assert!(svg.contains("#1450c4"));
        assert!(svg.contains("#b3261e"));
        assert!(svg.contains("line-through"));
        assert!(svg.contains("made-up"));
        assert!(svg.contains("flavour"));
        assert!(svg.contains("STIX"));
        assert_eq!(
            TextBox::pieces_of("{T}:"),
            vec![(true, "T".to_owned()), (false, ":".to_owned())]
        );
    }
}
