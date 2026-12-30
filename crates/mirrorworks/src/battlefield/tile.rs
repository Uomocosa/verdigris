use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures};

pub struct Tile;

#[atomic_delegates]
impl Tile {
    pub fn svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {}
    pub fn art_svg(
        face: &CardFace,
        pictures: &Pictures,
        device_size: Option<(u32, u32)>,
    ) -> String {
    }
    pub fn badges_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn counters_svg(face: &CardFace) -> String {}
    pub fn power_toughness_width(face: &CardFace, pictures: &Pictures) -> f32 {}
    pub fn power_toughness_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn tapped_svg(face: &CardFace) -> String {}
    pub fn band_path() -> String {}
    pub fn rounded_path(x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) -> String {}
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
        let svg = Tile::svg(&face(), &pictures, None);
        assert!(svg.contains("viewBox=\"0 0 140 110\""));
        assert!(svg.contains("#175636"));
        assert!(svg.contains("Colossal Dreadmaw"));
        assert!(svg.contains("6/6"));
        assert!(svg.contains("card-noise:"));
        assert!(svg.contains("#3d6fe0"));
        assert!(svg.contains(">+\u{32}<"));
        assert!(svg.contains("feColorMatrix"));
        assert!(svg.contains("0.29502 0.3861 0.03888"));
        assert!(Tile::art_svg(&face(), &pictures, None).contains("height=\"73\""));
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
        let long_svg = Tile::svg(&long, &pictures, None);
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
        many_counters.counters = [
            ("+1/+1", 2),
            ("-1/-1", 1),
            ("+1/+1", 1),
            ("Charge", 3),
            ("Loyalty", 4),
            ("Poison", 1),
        ]
        .iter()
        .map(|(label, amount)| Counter {
            label: (*label).to_owned(),
            amount: *amount,
        })
        .collect();
        let counters = Tile::counters_svg(&many_counters);
        assert!(counters.contains(">+\u{33}<"));
        assert!(counters.contains(">\u{2212}1<"));
        assert!(counters.contains(">\u{2026}<"));
        assert_eq!(counters.matches("<circle").count(), 8);
    }

    #[test]
    fn outlines_stay_inside_their_rectangles() {
        let face = CardFace {
            name: "Colossal Dreadmaw".to_owned(),
            frame: Frame::Green,
            mana_cost: Vec::new(),
            type_line: CardFace::printed("Creature"),
            rules_text: Vec::new(),
            flavor_text: None,
            power_toughness: Some(CardFace::printed("6/6")),
            badges: Vec::new(),
            counters: Vec::new(),
            is_tapped: false,
            credits: None,
        };
        let pictures = Pictures::default();
        let inside = |svg: &str, rect: (f32, f32, f32, f32)| {
            let (min_x, min_y, max_x, max_y) = rect;
            let point = |x: f32, y: f32| {
                x >= min_x - 0.01 && x <= max_x + 0.01 && y >= min_y - 0.01 && y <= max_y + 0.01
            };
            let mut ok = true;
            for after in svg.split("<path d=\"").skip(1) {
                let Some(path) = after.split('"').next() else {
                    continue;
                };
                let nums: Vec<f32> = path
                    .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
                    .filter_map(|part| part.parse::<f32>().ok())
                    .collect();
                if nums.len() != 34 {
                    return false;
                }
                let at = |index: usize| nums.get(index).copied().unwrap_or(0.0);
                let ends = [
                    (at(0), at(1)),
                    (at(2), at(1)),
                    (at(8), at(9)),
                    (at(8), at(10)),
                    (at(16), at(17)),
                    (at(18), at(17)),
                    (at(24), at(25)),
                    (at(24), at(26)),
                    (at(32), at(33)),
                ];
                let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) =
                    (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
                for (x, y) in ends {
                    ok &= point(x, y);
                    lo_x = lo_x.min(x);
                    lo_y = lo_y.min(y);
                    hi_x = hi_x.max(x);
                    hi_y = hi_y.max(y);
                }
                let expected = [
                    (hi_x, lo_y + at(4)),
                    (hi_x - at(11), hi_y),
                    (lo_x, hi_y - at(20)),
                    (lo_x + at(27), lo_y),
                ];
                for (arc, want) in [
                    (8_usize, expected[0]),
                    (16, expected[1]),
                    (24, expected[2]),
                    (32, expected[3]),
                ] {
                    let (want_x, want_y) = want;
                    ok &= (at(arc) - want_x).abs() <= 0.01 && (at(arc + 1) - want_y).abs() <= 0.01;
                }
            }
            ok
        };
        let name_bar = Tile::name_bar_svg(&face, &pictures, "#000000");
        assert!(
            inside(&name_bar, (7.0, 6.5, 133.0, 23.5)),
            "name bar outline leaves its bar"
        );
        let plate = Tile::power_toughness_svg(&face, &pictures);
        assert!(
            inside(&plate, (95.0, 86.0, 137.0, 107.0)),
            "plate outline leaves its plate"
        );
    }
}
