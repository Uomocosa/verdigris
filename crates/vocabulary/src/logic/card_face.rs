use crate::logic;
use crate::terms;

/// One printed face of a card.
///
/// 712.8. Each face of a double-faced card that isn’t a meld card has its own set of
/// characteristics. The front face of each meld card and the combined face formed by a
/// meld pair each has its own set of characteristics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFace {
    pub name: terms::CardName,
    pub cost: logic::Cost,
    pub stated_colors: Vec<terms::Color>,
    pub type_line: logic::TypeLine,
    pub power_toughness: Option<terms::PowerToughness>,
    pub text: Vec<logic::Ability>,
}
