use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures};

pub struct Tile;

#[atomic_delegates]
impl Tile {
    pub fn svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn badges_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn counters_svg(face: &CardFace) -> String {}
    pub fn power_toughness_width(face: &CardFace, pictures: &Pictures) -> f32 {}
    pub fn power_toughness_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn tapped_svg(face: &CardFace) -> String {}
    pub fn band_path() -> String {}
    pub fn name_bar_svg(face: &CardFace, pictures: &Pictures, line: &str) -> String {}
    pub fn name_text(face: &CardFace, pictures: &Pictures, available: f32) -> (String, f32) {}
}

#[cfg(test)]
mod tests {
    use crate::{Badge, CardFace, Change, Counter, Frame, Pictures, TextLine};

    use super::Tile;

    #[test]
    fn test_usage() {
        let face = || CardFace {
            name: "Colossal Dreadmaw".to_owned(),
            frame: Frame::Green,
            mana_cost: Vec::new(),
            type_line: TextLine {
                words: "Creature".to_owned(),
                change: Change::Printed,
            },
            rules_text: Vec::new(),
            flavor_text: None,
            power_toughness: Some(TextLine {
                words: "6/6".to_owned(),
                change: Change::Printed,
            }),
            badges: vec![Badge::Trample, Badge::Flying],
            counters: vec![Counter {
                label: "+1/+1".to_owned(),
                amount: 2,
            }],
            is_tapped: true,
            credits: None,
        };
        let pictures = Pictures::default();
        let svg = Tile::svg(&face(), &pictures);
        assert!(svg.contains("viewBox=\"0 0 140 110\""));
        assert!(svg.contains("#175636"));
        assert!(svg.contains("Colossal Dreadmaw"));
        assert!(svg.contains("6/6"));
        assert!(svg.contains("card-noise:"));
        assert!(svg.contains("#3d6fe0"));
        assert!(svg.contains(">+\u{32}<"));
        assert!(svg.contains("feColorMatrix"));
        assert!(svg.contains("0.29502 0.3861 0.03888"));
        assert!(Tile::art_svg(&face(), &pictures).contains("height=\"73\""));
        assert!(Tile::badges_svg(&face(), &pictures).contains("translate(6 89)"));
        assert!(Tile::power_toughness_svg(&face(), &pictures).contains("6/6"));
        assert_eq!(Tile::power_toughness_width(&face(), &pictures), 42.0);
        assert!(Tile::tapped_svg(&face()).contains("<circle"));
        assert!(!Tile::tapped_svg(&face()).contains("<rect"));
        let mut big = face();
        big.power_toughness = Some(TextLine {
            words: "10/10".to_owned(),
            change: Change::Raised,
        });
        assert!(Tile::power_toughness_width(&big, &pictures) > 42.0);
        assert!(
            Tile::power_toughness_svg(&big, &pictures)
                .contains(crate::CardFace::changed_color(Change::Raised))
        );
        let mut long = face();
        long.name = "A Very Long Name Indeed Yes Indeed It Really Is".to_owned();
        long.is_tapped = false;
        let long_svg = Tile::svg(&long, &pictures);
        assert!(long_svg.contains('\u{2026}'));
        assert!(!long_svg.contains("A Very Long Name Indeed Yes Indeed It Really Is"));
        let mut many_badges = face();
        many_badges.badges = vec![
            Badge::Flying,
            Badge::Reach,
            Badge::Trample,
            Badge::Haste,
            Badge::Menace,
            Badge::Vigilance,
        ];
        let badges = Tile::badges_svg(&many_badges, &pictures);
        assert!(badges.contains("width=\"13."));
        let mut many_counters = face();
        many_counters.counters = vec![
            Counter {
                label: "+1/+1".to_owned(),
                amount: 2,
            },
            Counter {
                label: "-1/-1".to_owned(),
                amount: 1,
            },
            Counter {
                label: "+1/+1".to_owned(),
                amount: 1,
            },
            Counter {
                label: "Charge".to_owned(),
                amount: 3,
            },
            Counter {
                label: "Loyalty".to_owned(),
                amount: 4,
            },
            Counter {
                label: "Poison".to_owned(),
                amount: 1,
            },
        ];
        let counters = Tile::counters_svg(&many_counters);
        assert!(counters.contains(">+\u{33}<"));
        assert!(counters.contains(">\u{2212}1<"));
        assert!(counters.contains(">\u{2026}<"));
        assert_eq!(counters.matches("<circle").count(), 8);
    }
}
