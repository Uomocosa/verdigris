use crate::cards;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HybridColorChoice {
    pub cost: cards::Mana,
    pub slot: usize,
    pub paid_with_first: cards::Mana,
    pub paid_with_second: cards::Mana,
}
