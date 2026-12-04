use crate::logic;
use crate::terms;

#[must_use]
pub fn destroy(target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Destroy,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: Some(target.into()),
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn exile(target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Exile,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: Some(target.into()),
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn put(object: impl Into<logic::PutObject>) -> logic::PutEffect {
    logic::PutEffect {
        object: object.into(),
    }
}

#[must_use]
pub fn counter(target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Counter,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: Some(target.into()),
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn draw(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Draw(count.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn mill(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Mill(count.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn lose_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseLife(amount.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn get(got: impl logic::Gets) -> logic::Effect {
    let kind = got.kind();
    let duration = match &kind {
        terms::EffectKind::ModifyPowerToughness { .. }
        | terms::EffectKind::GainKeyword(_)
        | terms::EffectKind::BecomeColor(_) => terms::Duration::UntilEndOfTurn,
        _ => terms::Duration::Instant,
    };
    logic::Effect {
        kind,
        follow_ups: [None, None, None, None],
        duration,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn gain_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::GainLife(amount.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn discard(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Discard(count.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn gain(keyword: logic::Keyword) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::GainKeyword(keyword),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::UntilEndOfTurn,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn become_color(color: terms::Color) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::BecomeColor(vec![color]),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::UntilEndOfTurn,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn additional_phase(phase: logic::Phase) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::AdditionalPhase(phase),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn win_the_game() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::WinTheGame,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn lose_the_game() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseTheGame,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn begin_the_game_on_the_battlefield() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::BeginTheGameOnTheBattlefield,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn regeneration_applied() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::RegenerationApplied,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn put_counters(kind: terms::CounterId, amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::PutCounters {
            kind,
            amount: amount.into(),
        },
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn destroy_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::DestroyAll(filter.into()),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn regenerate(target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Regenerate,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::UntilEndOfTurn,
        target: Some(target.into()),
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn double_power(target: impl Into<logic::Target>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::DoublePower,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::UntilEndOfTurn,
        target: Some(target.into()),
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn set_life_total(total: u32) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::SetLifeTotal(total),
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn sacrifice(
    count: impl Into<terms::Amount>,
    filter: impl Into<logic::Filter>,
) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Sacrifice {
            count: count.into(),
            filter: filter.into(),
        },
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn take_an_extra_turn() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::ExtraTurn,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn target(count: u32, filter: impl Into<logic::Filter>) -> logic::Target {
    logic::Target {
        count,
        filter: filter.into(),
    }
}

#[must_use]
pub const fn creates(count: u32, definition: logic::TokenDefinition) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::CreateTokens { count, definition },
        follow_ups: [None, None, None, None],
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
