/// 205.1.
///
/// The type line is printed directly below the illustration. It contains the card’s card type(s).
/// It also contains the card’s subtype(s) and supertype(s), if applicable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CardType {
    Creature,
    Instant,
    Sorcery,
    Land,
    Artifact,
    Enchantment,
    /// 308.1. Each kindred card has another card type. Casting and resolving a kindred card
    /// follows the rules for casting and resolving a card of the other card type.
    Kindred,
    Planeswalker,
    /// 315.
    ///
    /// Conspiracy cards are used only in limited play, particularly in the Conspiracy
    /// Draft variant (see rule 905). Conspiracy cards aren’t used in constructed play.
    Conspiracy,
}
