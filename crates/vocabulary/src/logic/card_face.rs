use crate::logic;
use crate::terms;

/// One printed face of a card.
///
/// 712.8. Each face of a double-faced card that isn’t a meld card has its own set of
/// characteristics. The front face of each meld card and the combined face formed by a
/// meld pair each has its own set of characteristics.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CardFace {
    pub name: terms::CardName,
    pub cost: logic::Mana,
    pub stated_colors: Vec<terms::Color>,
    pub type_line: logic::TypeLine,
    pub power_toughness: Option<terms::PowerToughness>,
    /// 306.5a The loyalty of a planeswalker card not on the battlefield is equal to the number
    /// printed in its lower right corner.
    pub loyalty: Option<u32>,
    /// Empty on every non-Attraction card.
    ///
    /// 717.1. Attraction is an artifact subtype seen only on nontraditional Magic cards.
    /// Each Attraction has an “Astrotorium” card back rather than a traditional
    /// Magic card back and has a column of circled numbers on the right side of its text
    /// box. Numbers in white text on a brightly colored background are said to be “lit up”
    /// on those cards. Note that multiple Attraction cards with the same English name may
    /// have different numbers lit up.
    pub lit_up: Vec<u32>,
    pub text: Vec<logic::Ability>,
    /// Keywords a copy effect adds to this face (707.2: the copy acquires the copiable
    /// values of the original, as modified by other copy effects). They are characteristics
    /// of the copy, but they are not part of its rules text: 702.165c "Any abilities gained
    /// by a permanent, whether due to a copy effect ... are not granted by a backup ability."
    /// `CardDefinition::keywords` reads them after the text's keywords, with no text attached.
    pub added_keywords: Vec<logic::Keyword>,
}
