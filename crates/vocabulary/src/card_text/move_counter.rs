use crate::THIS;
use crate::logic;
use crate::terms;

#[must_use]
pub fn move_counter(amount: terms::CounterAmount) -> terms::CounterMove {
    let terms::CounterAmount { count, kind } = amount;
    terms::CounterMove {
        effect: logic::Effect::from_kind(terms::EffectKind::MoveCounters {
            kind,
            amount: count.clone(),
            from: THIS.into(),
        }),
        kind,
        amount: count,
    }
}
