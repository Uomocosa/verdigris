use crate::terms;

/// One planeswalker loyalty cost: [+N], [-N], [-X] or [0] (107.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LoyaltyCost {
    Plus(u32),
    Minus(u32),
    MinusX,
    Zero,
}

/// Everything a card can print in a cost or ability: mana symbols, tap and untap, loyalty, and the
/// symbols from the Planechase and other casual variants.
///
/// # See also
///
/// 107.5. The tap symbol is {T}. The tap symbol in an activation cost means “Tap this permanent.” A
/// permanent that’s already tapped can’t be tapped again to pay the cost. A creature’s activated
/// ability with the tap symbol in its activation cost can’t be activated unless the creature has
/// been under its controller’s control continuously since their most recent turn began. See rule
/// 302.6.
///
/// 107.6. The untap symbol is {Q}. The untap symbol in an activation cost means “Untap this
/// permanent.” A permanent that’s already untapped can’t be untapped again to pay the cost. A
/// creature’s activated ability with the untap symbol in its activation cost can’t be activated
/// unless the creature has been under its controller’s control continuously since their most recent
/// turn began. See rule 302.6.
///
/// 107.7. Each activated ability of a planeswalker has a loyalty symbol in its cost. Positive
/// loyalty symbols point upward and feature a plus sign followed by a number. Negative loyalty
/// symbols point downward and feature a minus sign followed by a number or an X. Neutral loyalty
/// symbols don’t point in either direction and feature a 0. [+N] means “Put N loyalty counters on
/// this permanent,” [-N] means “Remove N loyalty counters from this permanent,” and [0] means “Put
/// zero loyalty counters on this permanent.” Loyalty symbols may also appear in abilities that
/// modify loyalty costs.
///
/// 107.11. The Planeswalker symbol is {PW}. It appears on one face of the planar die used in the
/// Planechase casual variant. It has five tines at the top and tapers to a point at the bottom. See
/// rule 901, “Planechase.”
///
/// 107.12. The chaos symbol is {CHAOS}. It appears on one face of the planar die used in the
/// Planechase casual variant, as well as in abilities that refer to the results of rolling the
/// planar die. It looks like a swirling vortex. See rule 901, “Planechase.”
///
/// 107.14. The energy symbol is {E}. It represents one energy counter. To pay {E}, a player removes
/// one energy counter from themselves.
///
/// 107.17. The ticket symbol is {TK}. It represents one ticket counter.
///
/// 107.18. The pawprint symbol is {P}. This symbol is used to indicate the modes on some modal
/// spells, and does not represent a cost, mana, counters, or any type of persistent resource. See
/// rule 700.2i.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbol {
    Mana(terms::ManaSymbol),
    Tap,
    Untap,
    Loyalty(LoyaltyCost),
    Energy,
    Ticket,
    Pawprint,
    Planeswalker,
    Chaos,
}

impl From<terms::ManaSymbol> for Symbol {
    fn from(symbol: terms::ManaSymbol) -> Self {
        Self::Mana(symbol)
    }
}

impl TryFrom<Symbol> for terms::ManaSymbol {
    type Error = terms::NotManaSymbol;

    fn try_from(symbol: Symbol) -> Result<Self, Self::Error> {
        match symbol {
            Symbol::Mana(symbol) => Ok(symbol),
            Symbol::Tap
            | Symbol::Untap
            | Symbol::Loyalty(_)
            | Symbol::Energy
            | Symbol::Ticket
            | Symbol::Pawprint
            | Symbol::Planeswalker
            | Symbol::Chaos => Err(terms::NotManaSymbol),
        }
    }
}
