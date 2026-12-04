use derive_more::Deref;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct CounterId(pub &'static str);
