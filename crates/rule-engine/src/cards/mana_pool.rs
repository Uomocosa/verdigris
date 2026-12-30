use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;

use crate::cards;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManaPool {
    pub white: u32,
    pub blue: u32,
    pub black: u32,
    pub red: u32,
    pub green: u32,
    pub colorless: u32,
}

impl Default for ManaPool {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl ManaPool {
    pub const EMPTY: Self = Self {
        white: 0,
        blue: 0,
        black: 0,
        red: 0,
        green: 0,
        colorless: 0,
    };

    #[must_use]
    pub const fn plus(self, symbol: cards::ManaSymbol) -> Self {
        match symbol {
            cards::ManaSymbol::White => Self {
                white: self.white.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Blue => Self {
                blue: self.blue.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Black => Self {
                black: self.black.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Red => Self {
                red: self.red.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Green => Self {
                green: self.green.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Colorless => Self {
                colorless: self.colorless.saturating_add(1),
                ..self
            },
            cards::ManaSymbol::Generic(amount) => Self {
                colorless: self.colorless.saturating_add(amount),
                ..self
            },
            cards::ManaSymbol::Variable(_)
            | cards::ManaSymbol::Snow
            | cards::ManaSymbol::Hybrid(_, _)
            | cards::ManaSymbol::TwoHybrid(_)
            | cards::ManaSymbol::ColorlessHybrid(_)
            | cards::ManaSymbol::Phyrexian(_)
            | cards::ManaSymbol::PhyrexianHybrid(_, _)
            | cards::ManaSymbol::Half(_)
            | cards::ManaSymbol::Infinity => self,
        }
    }
}

#[atomic_delegates]
impl ManaPool {
    #[must_use]
    pub fn pay(&mut self, cost: cards::Mana) -> bool {}

    #[must_use]
    pub fn automatic_pay_mana(&mut self, cost: cards::Mana) -> cards::AutoPay {}

    pub fn take_one(&mut self, color: cards::Color) -> bool {}

    pub fn give_back_one(&mut self, color: cards::Color) {}

    #[must_use]
    pub fn assign_hybrid_phyrexian(&mut self, cost: cards::Mana) -> bool {}

    #[must_use]
    pub fn assign_hybrid(&mut self, cost: cards::Mana) -> bool {}

    #[must_use]
    pub fn hybrid_color_question(
        &self,
        cost: cards::Mana,
        has_mana_source: bool,
    ) -> Option<cards::HybridColorChoice> {
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::mana;

    #[test]
    fn test_usage() {
        assert_eq!(cards::ManaPool::default(), cards::ManaPool::EMPTY);
        let pool = mana![2, G];
        assert_eq!(pool.green, 1);
        assert_eq!(pool.colorless, 2);
        assert_eq!(cards::ManaPool::EMPTY.plus(cards::ManaSymbol::Blue).blue, 1);
        let mut pool = mana![1, B, B];
        assert!(pool.pay(cost![1, B, B]));
        assert_eq!(pool, cards::ManaPool::EMPTY);
    }
}
