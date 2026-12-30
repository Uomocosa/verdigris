use crate::logic;
use crate::terms;

/// The characteristics an ability or rules lists for a face-down object (708.2); any listed
/// characteristics are the copiable values of that object’s characteristics.
///
/// The types listed here are added to Creature (708.2a); the power and toughness default to 2/2
/// when none is listed.
///
/// # Notes
///
/// No name, supertype or loyalty can be listed and Creature is always among the listed types, so a
/// 708.2 list naming other characteristics (for example a non-creature face-down permanent) cannot
/// be written yet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct FaceDownCharacteristics {
    pub types: Vec<terms::CardType>,
    pub subtypes: Vec<terms::SubtypeId>,
    pub colors: Vec<terms::Color>,
    pub power_toughness: Option<terms::PowerToughness>,
    pub keywords: Vec<logic::Keyword>,
}

/// 702.37a/702.168a: a morph or disguise cast's listed characteristics.
///
/// “as a 2/2 face-down creature with no text, no name, no subtypes, and no mana cost” —
/// before any the keyword adds (disguise's ward {2}).
pub const FACE_DOWN_2_2: FaceDownCharacteristics = FaceDownCharacteristics {
    types: Vec::new(),
    subtypes: Vec::new(),
    colors: Vec::new(),
    power_toughness: None,
    keywords: Vec::new(),
};

impl FaceDownCharacteristics {
    /// 708.2a: the permanent is a creature, with the listed types added to Creature.
    #[must_use]
    pub fn listed_types(&self) -> Vec<terms::CardType> {
        let mut types = vec![terms::CardType::Creature];
        for card_type in &self.types {
            if !types.contains(card_type) {
                types.push(*card_type);
            }
        }
        types
    }

    const DEFAULT_PT: terms::PowerToughness = terms::PowerToughness {
        power: 2,
        toughness: 2,
    };

    /// 708.2a: "it becomes a 2/2 face-down creature", unless a power and toughness is listed.
    #[must_use]
    pub const fn listed_pt(&self) -> terms::PowerToughness {
        match self.power_toughness {
            Some(listed) => listed,
            None => Self::DEFAULT_PT,
        }
    }

    #[must_use]
    pub fn artifact(mut self) -> Self {
        if !self.types.contains(&terms::CardType::Artifact) {
            self.types.push(terms::CardType::Artifact);
        }
        self
    }

    #[must_use]
    pub fn subtype(mut self, subtype: terms::SubtypeId) -> Self {
        if !self.subtypes.contains(&subtype) {
            self.subtypes.push(subtype);
        }
        self
    }

    #[must_use]
    pub fn color(mut self, color: terms::Color) -> Self {
        if !self.colors.contains(&color) {
            self.colors.push(color);
        }
        self
    }

    #[must_use]
    pub fn keyword(mut self, keyword: logic::Keyword) -> Self {
        if !self.keywords.contains(&keyword) {
            self.keywords.push(keyword);
        }
        self
    }

    #[must_use]
    pub const fn pt(mut self, power_toughness: terms::PowerToughness) -> Self {
        self.power_toughness = Some(power_toughness);
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::CYBERMAN;
    use crate::cost;
    use crate::keywords;
    use crate::pt;
    use crate::terms;

    use super::{FACE_DOWN_2_2, FaceDownCharacteristics};

    #[test]
    fn test_usage() {
        assert_eq!(FACE_DOWN_2_2, FaceDownCharacteristics::default());
        let plain = FaceDownCharacteristics::default();
        assert_eq!(plain.listed_types(), vec![terms::CardType::Creature]);
        assert_eq!(plain.listed_pt(), pt!(2, 2));
        assert_eq!(plain.subtypes, Vec::new());
        assert_eq!(plain.colors, Vec::new());
        assert_eq!(plain.keywords, Vec::new());
        let listed = FaceDownCharacteristics::default()
            .artifact()
            .subtype(CYBERMAN)
            .keyword(keywords::ward(cost![2]))
            .pt(pt!(2, 2));
        assert_eq!(
            listed.listed_types(),
            vec![terms::CardType::Creature, terms::CardType::Artifact]
        );
        assert_eq!(listed.listed_pt(), pt!(2, 2));
        assert_eq!(listed.subtypes, vec![CYBERMAN]);
        assert_eq!(listed.keywords, vec![keywords::ward(cost![2])]);
    }
}
