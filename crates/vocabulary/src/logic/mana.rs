use std::ops::BitAnd;

use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// The mana part of a cost: the mana symbols a spell or ability asks for.
///
/// 118.3a Paying mana is done by removing the indicated mana from a player’s mana pool.
///
/// A whole cost is `logic::Cost`; this is only its mana part.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Mana {
    pub white: u8,
    pub blue: u8,
    pub black: u8,
    pub red: u8,
    pub green: u8,
    pub colorless: u8,
    pub generic: u32,
    pub variable: u32,
    /// 107.4f: how many of each color count are Phyrexian mana symbols, indexed by
    /// `phyrexian_index` (white, blue, black, red, green). A plain Phyrexian symbol is
    /// counted in its color field too (`with_phyrexian`), so `phyrexian[i]` never
    /// exceeds that color's count.
    pub phyrexian: [u8; 5],
    /// 107.4f: hybrid Phyrexian mana symbols, ten unordered color pairs indexed by
    /// `phyrexian_hybrid_index`. A hybrid Phyrexian symbol is counted in neither
    /// component color field: it is paid with one mana of either color or 2 life.
    pub phyrexian_hybrid: [u8; 10],
    /// 107.4e: hybrid mana symbols, ten unordered color pairs indexed by
    /// `hybrid_index`. A hybrid symbol is counted in neither component color field:
    /// it is paid with one mana of either color.
    pub hybrid: [u8; 10],
}

impl Mana {
    #[must_use]
    pub const fn with_phyrexian(mut self, color: terms::Color) -> Self {
        match color {
            terms::Color::White => {
                self.phyrexian[0] = self.phyrexian[0].saturating_add(1);
                self.white = self.white.saturating_add(1);
            }
            terms::Color::Blue => {
                self.phyrexian[1] = self.phyrexian[1].saturating_add(1);
                self.blue = self.blue.saturating_add(1);
            }
            terms::Color::Black => {
                self.phyrexian[2] = self.phyrexian[2].saturating_add(1);
                self.black = self.black.saturating_add(1);
            }
            terms::Color::Red => {
                self.phyrexian[3] = self.phyrexian[3].saturating_add(1);
                self.red = self.red.saturating_add(1);
            }
            terms::Color::Green => {
                self.phyrexian[4] = self.phyrexian[4].saturating_add(1);
                self.green = self.green.saturating_add(1);
            }
        }
        self
    }

    /// 107.4f: one hybrid Phyrexian mana symbol ({G/U/P} for green and blue). It is
    /// counted in neither color field: `mana_value` counts it once, and paying it
    /// with mana takes either component color.
    #[must_use]
    pub const fn with_phyrexian_hybrid(
        mut self,
        first: terms::Color,
        second: terms::Color,
    ) -> Self {
        match logic::phyrexian_hybrid_index(first, second) {
            0 => self.phyrexian_hybrid[0] = self.phyrexian_hybrid[0].saturating_add(1),
            1 => self.phyrexian_hybrid[1] = self.phyrexian_hybrid[1].saturating_add(1),
            2 => self.phyrexian_hybrid[2] = self.phyrexian_hybrid[2].saturating_add(1),
            3 => self.phyrexian_hybrid[3] = self.phyrexian_hybrid[3].saturating_add(1),
            4 => self.phyrexian_hybrid[4] = self.phyrexian_hybrid[4].saturating_add(1),
            5 => self.phyrexian_hybrid[5] = self.phyrexian_hybrid[5].saturating_add(1),
            6 => self.phyrexian_hybrid[6] = self.phyrexian_hybrid[6].saturating_add(1),
            7 => self.phyrexian_hybrid[7] = self.phyrexian_hybrid[7].saturating_add(1),
            8 => self.phyrexian_hybrid[8] = self.phyrexian_hybrid[8].saturating_add(1),
            _ => self.phyrexian_hybrid[9] = self.phyrexian_hybrid[9].saturating_add(1),
        }
        self
    }

    /// 107.4e: one hybrid mana symbol ({G/W} for green and white). It is counted
    /// in neither color field: `mana_value` counts it once (202.3f: the largest
    /// component, and both components are one mana), and paying it takes either
    /// component color.
    ///
    /// # Notes
    ///
    /// Not modelled: 107.4e's monocolored hybrid symbols ("A hybrid symbol such as
    /// {W/U} can be paid with either white or blue mana, and a monocolored hybrid
    /// symbol such as {2/B} can be paid with either one black mana or two mana of
    /// any type") and its colorless hybrids ({C/W} and kin, also labelled
    /// monocolored hybrid in 107.4). `plus` still rejects `TwoHybrid` and
    /// `ColorlessHybrid`.
    #[must_use]
    pub const fn with_hybrid(mut self, first: terms::Color, second: terms::Color) -> Self {
        match logic::hybrid_index(first, second) {
            0 => self.hybrid[0] = self.hybrid[0].saturating_add(1),
            1 => self.hybrid[1] = self.hybrid[1].saturating_add(1),
            2 => self.hybrid[2] = self.hybrid[2].saturating_add(1),
            3 => self.hybrid[3] = self.hybrid[3].saturating_add(1),
            4 => self.hybrid[4] = self.hybrid[4].saturating_add(1),
            5 => self.hybrid[5] = self.hybrid[5].saturating_add(1),
            6 => self.hybrid[6] = self.hybrid[6].saturating_add(1),
            7 => self.hybrid[7] = self.hybrid[7].saturating_add(1),
            8 => self.hybrid[8] = self.hybrid[8].saturating_add(1),
            _ => self.hybrid[9] = self.hybrid[9].saturating_add(1),
        }
        self
    }

    #[must_use]
    pub const fn with_variable(mut self) -> Self {
        self.variable = self.variable.saturating_add(1);
        self
    }

    pub const fn plus(
        self,
        symbol: terms::ManaSymbol,
    ) -> Result<Self, terms::UnsupportedManaSymbol> {
        match symbol {
            terms::ManaSymbol::White => Ok(Self {
                white: self.white.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Blue => Ok(Self {
                blue: self.blue.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Black => Ok(Self {
                black: self.black.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Red => Ok(Self {
                red: self.red.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Green => Ok(Self {
                green: self.green.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Colorless => Ok(Self {
                colorless: self.colorless.saturating_add(1),
                ..self
            }),
            terms::ManaSymbol::Generic(amount) => Ok(Self {
                generic: self.generic.saturating_add(amount),
                ..self
            }),
            terms::ManaSymbol::Variable(_) => Ok(self.with_variable()),
            terms::ManaSymbol::Phyrexian(color) => Ok(self.with_phyrexian(color)),
            terms::ManaSymbol::PhyrexianHybrid(first, second) => {
                Ok(self.with_phyrexian_hybrid(first, second))
            }
            terms::ManaSymbol::Hybrid(first, second) => Ok(self.with_hybrid(first, second)),
            terms::ManaSymbol::Snow
            | terms::ManaSymbol::TwoHybrid(_)
            | terms::ManaSymbol::ColorlessHybrid(_)
            | terms::ManaSymbol::Half(_)
            | terms::ManaSymbol::Infinity => Err(terms::UnsupportedManaSymbol(symbol)),
        }
    }
}

#[rustfmt::skip]
impl Mana {
    #[must_use]
    pub const fn scaled_by(self, times: terms::Amount) -> terms::ScaledCost {
        terms::ScaledCost { cost: self, times }
    }
}

#[rustfmt::skip]
impl std::ops::Mul<terms::Amount> for Mana {
    type Output = terms::ScaledCost;

    fn mul(self, times: terms::Amount) -> Self::Output { self.scaled_by(times) }
}

#[atomic_delegates]
impl std::ops::Mul<terms::Count> for Mana {
    type Output = terms::CostAmount;

    fn mul(self, per: terms::Count) -> Self::Output {}
}

/// The two ways a printed symbol fails to become a cost: it is not mana, or this cost cannot hold
/// it.
#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
pub enum ManaFromSymbolError {
    #[error(transparent)]
    NotManaSymbol(#[from] terms::NotManaSymbol),
    #[error(transparent)]
    UnsupportedManaSymbol(#[from] terms::UnsupportedManaSymbol),
}

impl TryFrom<terms::Symbol> for Mana {
    type Error = ManaFromSymbolError;

    fn try_from(symbol: terms::Symbol) -> Result<Self, Self::Error> {
        let mana = terms::ManaSymbol::try_from(symbol)?;
        Ok(Self::default().plus(mana)?)
    }
}

#[atomic_delegates]
impl Mana {
    /// 107.4f: every Phyrexian mana symbol in the cost, plain and hybrid together:
    /// each "can be paid either with one mana of its color or by paying 2 life".
    #[must_use]
    pub fn phyrexian_total(&self) -> u32 {}

    /// 107.4e A hybrid mana symbol is also a colored mana symbol, even if one of its components is
    /// colorless. Each one represents a cost that can be paid in one of two ways, as represented by
    /// the two halves of the symbol. A hybrid symbol such as {W/U} can be paid with either white or
    /// blue mana, and a monocolored hybrid symbol such as {2/B} can be paid with either one black
    /// mana or two mana of any type. A hybrid mana symbol is all of its component colors.
    ///
    /// This cost with one hybrid symbol in the given `hybrid_index` slot paid with one mana of
    /// `color`: the slot loses one symbol and that color's count gains one. A color that is not
    /// one of the slot's pair, or a slot with no symbol left, leaves the cost unchanged. The
    /// monocolored hybrid {2/B} is not modelled (see `with_hybrid`).
    #[must_use]
    pub fn paying_one_hybrid_with(self, slot: usize, color: terms::Color) -> Self {}

    #[must_use]
    pub fn printed_symbols(&self) -> Vec<terms::ManaSymbol> {}

    /// 107.4f: the Phyrexian mana symbols in this cost, one entry per symbol, in
    /// printed order (plain symbols by color, then hybrid Phyrexian symbols by
    /// color pair). Each entry "can be paid either with one mana of its color or
    /// by paying 2 life".
    #[must_use]
    pub fn phyrexian_symbols(&self) -> Vec<terms::ManaSymbol> {}

    /// 107.4f: this cost with the named Phyrexian symbols paid with life instead of
    /// mana, so they no longer require mana. A plain symbol stops counting in its
    /// color; a hybrid Phyrexian symbol leaves its pair. Symbols not in the cost
    /// are left alone.
    #[must_use]
    pub fn paying_life_for(self, symbols: &[terms::ManaSymbol]) -> Self {}

    /// 202.3. The mana value of an object is a number equal to the total amount of mana in its
    /// mana cost, regardless of color.
    ///
    /// # Notes
    ///
    /// 202.3e: an {X} counts as 0 here, its value off the stack. 202.3f: a plain hybrid
    /// symbol counts once, through `hybrid` (its largest component is one mana), and a
    /// hybrid Phyrexian symbol counts once, through `phyrexian_hybrid`. 202.3g: a Phyrexian symbol
    /// is counted once, through its color field (`with_phyrexian`) — plus, for a hybrid
    /// Phyrexian, through `phyrexian_hybrid`.
    #[must_use]
    pub fn mana_value(&self) -> u32 {}

    /// A cost repeated `times` times, saturating each field (a cost can exceed a `u8`).
    #[must_use]
    pub fn times(self, times: u32) -> Self {}

    /// 601.2f The player determines the total cost of the spell. Usually this is just the
    /// mana cost. Some spells have additional or alternative costs. Some effects may
    /// increase or reduce the cost to pay, or may provide other alternative costs. Costs
    /// may include paying mana, tapping permanents, sacrificing permanents, discarding
    /// cards, and so on. The total cost is the mana cost or alternative cost (as determined
    /// in rule 601.2b), plus all additional costs and cost increases, and minus all cost
    /// reductions. If multiple cost reductions apply, the player may apply them in any
    /// order. If the mana component of the total cost is reduced to nothing by cost
    /// reduction effects, it is considered to be {0}. It can’t be reduced to less than
    /// {0}. Once the total cost is determined, any effects that directly affect the total
    /// cost are applied. Then the resulting total cost becomes “locked in.” If effects
    /// would change the total cost after this time, they have no effect.
    ///
    /// Every numeric field saturating-adds.
    ///
    /// # Notes
    ///
    /// `variable` adds: it counts {X} symbols in the printed cost
    /// (`printed_symbols`), so an increase printed with {X} adds a symbol.
    /// `phyrexian`, `phyrexian_hybrid` and `hybrid` add slot by slot, like the color
    /// counts (107.4f: "A Phyrexian mana symbol represents a cost that can be paid
    /// either with one mana of its color or by paying 2 life").
    #[must_use]
    pub fn increased_by(self, other: Mana) -> Self {}

    /// 118.7a Effects that reduce a cost by an amount of generic mana affect only the
    /// generic mana component of that cost. They can’t affect the colored or colorless
    /// mana components of that cost.
    ///
    /// 118.7b If a cost is reduced by an amount of colored or colorless mana, but the
    /// cost doesn’t require mana of that type, the cost is reduced by that amount of
    /// generic mana.
    ///
    /// 118.7c If a cost is reduced by an amount of colored mana that exceeds its mana
    /// component of that color, the cost’s mana component of that color is reduced to
    /// nothing and the cost’s generic mana component is reduced by the difference.
    ///
    /// 118.7d If a cost is reduced by an amount of colorless mana that exceeds its
    /// colorless mana component, the cost’s colorless mana component is reduced to
    /// nothing and the cost’s generic mana component is reduced by the difference.
    ///
    /// Saturating at {0}: 601.2f "It can't be reduced to less than {0}."
    ///
    /// # Notes
    ///
    /// 118.7e ("If a cost is reduced by an amount of mana represented by a hybrid
    /// mana symbol, the player paying that cost chooses one half of that symbol at
    /// the time the cost reduction is applied") and 118.7g (snow: "the cost is
    /// reduced by that much generic mana") are not modelled for a plain hybrid
    /// symbol today: a reduction's `hybrid` is ignored (it neither reduces a
    /// component color nor spills to generic), because the payer's choice of half
    /// has no input here. A plain-color reduction does not reduce a hybrid symbol
    /// in the cost either: its pair count is unchanged and the reduction spills to
    /// generic instead, as it does for a hybrid Phyrexian symbol. 118.7f (Phyrexian: "the cost is
    /// reduced by one mana of that symbol's color") needs no separate case for a
    /// plain symbol: `with_phyrexian` already counts the symbol in its color
    /// field, and this method ignores the reduction's `phyrexian` fields so they
    /// are not counted twice. A plain Phyrexian count is capped at its color's
    /// remaining count, so a reduced-away symbol stops being payable with life.
    ///
    /// `variable` is unchanged and a reduction's `variable` is ignored: 107.3a
    /// the controller "chooses and announces the value of X" as part of casting
    /// (601.2b), before 601.2f determines the total cost, and no announced value
    /// is an input here; `variable` counts {X} symbols, it is not a generic
    /// amount (107.4b: variable symbols "represent generic mana in costs").
    /// The cost's own Phyrexian counts survive, capped at their color's remaining
    /// count, so `printed_symbols` never prints a Phyrexian symbol of a color the
    /// cost no longer requires.
    #[must_use]
    pub fn reduced_by(self, other: Mana) -> Self {}
}

#[atomic_delegates]
impl BitAnd<terms::PermanentActivation> for Mana {
    type Output = logic::Cost;

    fn bitand(self, permanent: terms::PermanentActivation) -> Self::Output {}
}

#[atomic_delegates]
impl BitAnd<logic::CostOrEffect> for Mana {
    type Output = logic::Cost;

    fn bitand(self, action: logic::CostOrEffect) -> Self::Output {}
}

#[atomic_delegates]
impl BitAnd<terms::SelfCost> for Mana {
    type Output = logic::Cost;

    fn bitand(self, self_cost: terms::SelfCost) -> Self::Output {}
}

#[atomic_delegates]
impl BitAnd<terms::TapOthers> for Mana {
    type Output = logic::Cost;

    fn bitand(self, tap_others: terms::TapOthers) -> Self::Output {}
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
            logic::Mana::try_from(terms::Symbol::Mana(green)),
            Ok(cost![G])
        );
        assert_eq!(
            logic::Mana::try_from(terms::Symbol::Tap),
            Err(logic::ManaFromSymbolError::NotManaSymbol(
                terms::NotManaSymbol
            ))
        );
        let snow = terms::ManaSymbol::Snow;
        assert_eq!(
            logic::Mana::try_from(terms::Symbol::Mana(snow)),
            Err(logic::ManaFromSymbolError::UnsupportedManaSymbol(
                terms::UnsupportedManaSymbol(snow)
            ))
        );
    }

    #[test]
    fn costs_scale_into_scaled_costs() {
        let once = terms::ScaledCost::from(cost![1, B]);
        assert_eq!(once.cost, cost![1, B]);
        assert_eq!(once.times, terms::Amount::Fixed(1));
        let repeated = cost![2] * terms::Amount::Fixed(3);
        assert_eq!(repeated.cost, cost![2]);
        assert_eq!(repeated.times, terms::Amount::Fixed(3));
    }

    #[test]
    fn test_usage() {
        let cost = cost![1, B, B];
        assert_eq!(cost.generic, 1);
        assert_eq!(cost.black, 2);
        assert_eq!(cost.red, 0);
        assert_eq!(
            logic::Mana::default().plus(terms::ManaSymbol::Red).expect("red mana").red,
            1
        );
        assert_eq!(
            logic::Mana::default()
                .plus(terms::ManaSymbol::Colorless)
                .expect("colorless mana")
                .colorless,
            1
        );
        let hybrid = terms::ManaSymbol::Hybrid(terms::Color::White, terms::Color::Blue);
        assert_eq!(
            logic::Mana::default().plus(hybrid),
            Ok(logic::Mana::default().with_hybrid(terms::Color::White, terms::Color::Blue))
        );
        assert_eq!(
            logic::Mana::default().plus(terms::ManaSymbol::TwoHybrid(terms::Color::Black)),
            Err(terms::UnsupportedManaSymbol(terms::ManaSymbol::TwoHybrid(
                terms::Color::Black
            ))),
            "107.4e: a monocolored hybrid symbol is not modelled"
        );
        assert_eq!(cost.variable, 0);
        assert_eq!(logic::Mana::default().with_variable().variable, 1);
        let phyrexian = logic::Mana::default().with_phyrexian(terms::Color::Red);
        assert_eq!(phyrexian.red, 1);
        assert_eq!(
            phyrexian.phyrexian.get(logic::phyrexian_index(terms::Color::Red)).copied(),
            Some(1)
        );
        assert_eq!(phyrexian.phyrexian_total(), 1);
        let two_phyrexian = phyrexian.with_phyrexian(terms::Color::Red);
        assert_eq!(two_phyrexian.red, 2, "107.4f: each Phyrexian symbol counts");
        assert_eq!(two_phyrexian.phyrexian_total(), 2);
        let hybrid_phyrexian =
            logic::Mana::default().with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue);
        assert_eq!(
            hybrid_phyrexian.green, 0,
            "107.4f: a hybrid Phyrexian symbol is in neither color field"
        );
        assert_eq!(hybrid_phyrexian.phyrexian_total(), 1);
        assert_eq!(
            logic::Mana::default().plus(terms::ManaSymbol::PhyrexianHybrid(
                terms::Color::Green,
                terms::Color::Blue,
            )),
            Ok(hybrid_phyrexian)
        );
        assert_eq!(
            logic::phyrexian_hybrid_index(terms::Color::Green, terms::Color::Blue),
            logic::phyrexian_hybrid_index(terms::Color::Blue, terms::Color::Green),
            "107.4f: a hybrid Phyrexian symbol's two colors are unordered"
        );
        let activation = cost![2, R] & terms::PermanentActivation::Untap;
        assert_eq!(activation.mana, cost![2, R]);
        assert_eq!(
            activation.permanent(),
            Some(terms::PermanentActivation::Untap)
        );
        assert_eq!(activation.self_cost(), None);
        assert_eq!(activation.tap_others(), None);
        assert_eq!(activation.return_to_hand(), None);
        let self_cost = cost![W] & terms::SelfCost::Discard;
        assert_eq!(self_cost.mana, cost![W]);
        assert_eq!(self_cost.self_cost(), Some(terms::SelfCost::Discard));
        let tap_others = cost![2] & terms::TapOthers::TotalPower(terms::TotalPower(1));
        assert_eq!(
            tap_others.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(1)))
        );
        assert_eq!(tap_others.permanent(), None);
        assert_eq!(logic::Cost::from(cost![1]).permanent(), None);
    }
}
