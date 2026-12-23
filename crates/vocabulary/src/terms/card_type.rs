/// 205.1.
///
/// The type line is printed directly below the illustration. It contains the card’s card type(s).
/// It also contains the card’s subtype(s) and supertype(s), if applicable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardType {
    Creature,
    Instant,
    Sorcery,
    Land,
    Artifact,
    Enchantment,
    Planeswalker,
    /// 315.
    ///
    /// Conspiracy cards are used only in limited play, particularly in the Conspiracy
    /// Draft variant (see rule 905). Conspiracy cards aren’t used in constructed play.
    Conspiracy,
}
