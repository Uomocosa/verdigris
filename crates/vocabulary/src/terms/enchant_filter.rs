use crate::logic;
use derive_more::Deref;

/// The filter that restricts what an Aura can enchant.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct EnchantFilter(pub logic::Filter);
