use atomic_delegate_macros::atomic_delegates;

use crate::{CardFace, Pictures};

pub struct BattlefieldCard;

#[atomic_delegates]
impl BattlefieldCard {
    pub fn svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {}
    pub fn badges_svg(face: &CardFace) -> String {}
    pub fn counters_svg(face: &CardFace) -> String {}
    pub fn power_toughness_svg(face: &CardFace) -> String {}
    pub fn tapped_svg(face: &CardFace) -> String {}
}

#[cfg(test)]
mod tests {
    use crate::{Badge, CardFace, Change, Counter, Frame, Pictures, TextLine};

    use super::BattlefieldCard;

    fn face() -> CardFace {
        CardFace {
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
        }
    }

    #[test]
    fn test_usage() {
        let svg = BattlefieldCard::svg(&face(), &Pictures::default());
        assert!(svg.contains("viewBox=\"0 0 140 110\""));
        assert!(svg.contains("#175636"));
        assert!(svg.contains("Colossal Dreadmaw"));
        assert!(svg.contains("6/6"));
        assert!(svg.contains("feTurbulence"));
        assert!(svg.contains("#3d6fe0"));
        assert!(BattlefieldCard::badges_svg(&face()).contains("translate(6 89)"));
        assert!(BattlefieldCard::power_toughness_svg(&face()).contains("6/6"));
        assert!(BattlefieldCard::tapped_svg(&face()).contains("opacity=\"0.72\""));
    }
}
