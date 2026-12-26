use crate::terms;

#[must_use]
pub const fn put_counters(amount: terms::CounterAmount) -> terms::CounterPut {
    terms::CounterPut { amount }
}
