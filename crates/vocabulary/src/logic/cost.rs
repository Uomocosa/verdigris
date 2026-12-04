use std::ops::BitAnd;

use atomic_delegate_macros::atomic_delegates;

use crate::terms;

/// 118.1.
///
/// A cost is an action or payment necessary to take another action or to stop another action from
/// taking place. To pay a cost, a player carries out the instructions specified by the spell,
/// ability, or effect that contains that cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cost {
    pub white: u8,
    pub blue: u8,
    pub black: u8,
    pub red: u8,
    pub green: u8,
    pub generic: u32,
    pub variable: u32,
    pub phyrexian: Option<terms::Color>,
}

impl Cost {
    #[must_use]
    pub const fn with_phyrexian(mut self, color: terms::Color) -> Self {
        self.phyrexian = Some(color);
        match color {
            terms::Color::White => self.white = 1,
            terms::Color::Blue => self.blue = 1,
            terms::Color::Black => self.black = 1,
            terms::Color::Red => self.red = 1,
            terms::Color::Green => self.green = 1,
        }
        self
    }

    #[must_use]
    pub const fn with_variable(mut self) -> Self {
        self.variable = self.variable.saturating_add(1);
        self
    }

    #[must_use]
    pub const fn plus(self, symbol: terms::ManaSymbol) -> Self {
        match symbol {
            terms::ManaSymbol::White => Self {
                white: self.white.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Blue => Self {
                blue: self.blue.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Black => Self {
                black: self.black.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Red => Self {
                red: self.red.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Green => Self {
                green: self.green.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Colorless => Self {
                generic: self.generic.saturating_add(1),
                ..self
            },
            terms::ManaSymbol::Generic(amount) => Self {
                generic: self.generic.saturating_add(amount),
                ..self
            },
            terms::ManaSymbol::Variable(_) => self.with_variable(),
            terms::ManaSymbol::Phyrexian(color) => self.with_phyrexian(color),
            terms::ManaSymbol::Snow
            | terms::ManaSymbol::Hybrid(_, _)
            | terms::ManaSymbol::TwoHybrid(_)
            | terms::ManaSymbol::ColorlessHybrid(_)
            | terms::ManaSymbol::PhyrexianHybrid(_, _)
            | terms::ManaSymbol::Half(_)
            | terms::ManaSymbol::Infinity => self,
        }
    }
}

impl TryFrom<terms::Symbol> for Cost {
    type Error = terms::NotManaSymbol;

    fn try_from(symbol: terms::Symbol) -> Result<Self, Self::Error> {
        let mana = terms::ManaSymbol::try_from(symbol)?;
        Ok(Self::default().plus(mana))
    }
}

#[atomic_delegates]
impl Cost {
    #[must_use]
    pub fn printed_symbols(&self) -> Vec<terms::ManaSymbol> {}
}

#[atomic_delegates]
impl BitAnd<terms::PermanentActivation> for Cost {
    type Output = terms::ActivationCost;

    fn bitand(self, permanent: terms::PermanentActivation) -> Self::Output {}
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::cost;

    #[test]
    fn symbols_convert_to_and_from_mana_symbols() {
        let green = terms::ManaSymbol::Green;
        assert_eq!(terms::Symbol::from(green), terms::Symbol::Mana(green));
        assert_eq!(
            terms::ManaSymbol::try_from(terms::Symbol::Mana(green)),
            Ok(green)
        );
        assert_eq!(
            terms::ManaSymbol::try_from(terms::Symbol::Tap),
            Err(terms::NotManaSymbol)
        );
        assert_eq!(
            terms::ManaSymbol::try_from(terms::Symbol::Loyalty(terms::LoyaltyCost::MinusX)),
            Err(terms::NotManaSymbol)
        );
        assert_eq!(
            logic::Cost::try_from(terms::Symbol::Mana(green)),
            Ok(cost![G])
        );
        assert_eq!(
            logic::Cost::try_from(terms::Symbol::Tap),
            Err(terms::NotManaSymbol)
        );
    }

    #[test]
    fn test_usage() {
        let cost = cost![1, B, B];
        assert_eq!(cost.generic, 1);
        assert_eq!(cost.black, 2);
        assert_eq!(cost.red, 0);
        assert_eq!(logic::Cost::default().plus(terms::ManaSymbol::Red).red, 1);
        assert_eq!(cost.variable, 0);
        assert_eq!(logic::Cost::default().with_variable().variable, 1);
        let phyrexian = logic::Cost::default().with_phyrexian(terms::Color::Red);
        assert_eq!(phyrexian.red, 1);
        assert_eq!(phyrexian.phyrexian, Some(terms::Color::Red));
        let activation = cost![2, R] & terms::PermanentActivation::Untap;
        assert_eq!(activation.mana, cost![2, R]);
        assert_eq!(
            activation.permanent,
            Some(terms::PermanentActivation::Untap)
        );
        assert_eq!(terms::ActivationCost::from(cost![1]).permanent, None);
    }
}
