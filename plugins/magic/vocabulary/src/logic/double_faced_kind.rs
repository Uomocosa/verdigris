/// The kind of a double-faced card: which rules govern choosing and turning its faces.
///
/// 712.1. A double-faced card has a Magic card face on one side and either a Magic card
/// face or half of an oversized card face on the other. (It does not have a Magic card
/// back.) There are three kinds of double-faced cards: nonmodal double-faced cards
/// (previously called “transforming double-faced cards”), modal double-faced cards, and
/// meld cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DoubleFacedKind {
    /// 712.2: cast front face up by default, cast or enter “transformed” (back face
    /// up) only when an effect allows it (712.11a, 712.14a).
    Nonmodal,
    /// 712.3: the player chooses which face to cast (712.11b) or play as a land
    /// (712.12) before the card leaves the hand.
    Modal,
    /// 712.4: melds with its counterpart into one permanent (701.42, 712.4a) and
    /// cannot transform or convert (712.4c).
    Meld,
}
