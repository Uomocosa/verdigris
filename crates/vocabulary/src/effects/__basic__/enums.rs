use crate::cards;
use crate::counters;
use crate::effects;
use crate::rules;
use crate::terms;
use crate::turns;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffectKind {
    Damage(u32),
    Destroy,
    Regenerate,
    Exile,
    Counter,
    CreateTokens {
        count: u32,
        definition: effects::TokenDefinition,
    },
    Draw(u32),
    Mill(u32),
    LoseLife(u32),
    Poison(counters::CounterAmount),
    GainLife(u32),
    SetLifeTotal(u32),
    Discard(u32),
    Sacrifice(u32),
    ModifyPowerToughness {
        power: i32,
        toughness: i32,
    },
    DoublePower,
    GainKeyword(terms::Keyword),
    BecomeColor(Vec<cards::Color>),
    AdditionalPhase(turns::Phase),
    ExtraTurn,
    WinTheGame,
    DestroyAll(effects::Filter),
    Conditional {
        when: rules::Condition,
        then: Box<Self>,
        otherwise: Box<Self>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layered {
    ModifyPT { power: i32, toughness: i32 },
    GainKeyword(terms::Keyword),
    LoseKeyword(terms::Keyword),
    BecomeColor(Vec<cards::Color>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(Layered),
    Rule(rules::RuleChange),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Duration {
    UntilEndOfTurn,
    UntilEndOfCombat,
    WhileSourceOnBattlefield,
}
