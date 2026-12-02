use crate::logic;
use crate::logic::{Keyword, TokenDefinition};
use crate::terms;

/// The kind of thing a card's effect does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffectKind {
    Damage(u32),
    Destroy,
    Regenerate,
    Exile,
    Counter,
    CreateTokens {
        count: u32,
        definition: TokenDefinition,
    },
    Draw(u32),
    Mill(u32),
    LoseLife(u32),
    Poison(terms::CounterAmount),
    GainLife(u32),
    SetLifeTotal(u32),
    Discard(u32),
    Sacrifice(u32),
    ModifyPowerToughness {
        power: i32,
        toughness: i32,
    },
    DoublePower,
    GainKeyword(Keyword),
    BecomeColor(Vec<terms::Color>),
    AdditionalPhase(logic::Phase),
    ExtraTurn,
    WinTheGame,
    DestroyAll(logic::Filter),
    Conditional {
        when: logic::Condition,
        then: Box<Self>,
        otherwise: Box<Self>,
    },
}
