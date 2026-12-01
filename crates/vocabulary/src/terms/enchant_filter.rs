use crate::logic;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct EnchantFilter(pub logic::Filter);
