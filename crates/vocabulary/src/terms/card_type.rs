#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardType {
    Creature,
    Instant,
    Sorcery,
    Land,
    Artifact,
    Enchantment,
    Planeswalker,
}
