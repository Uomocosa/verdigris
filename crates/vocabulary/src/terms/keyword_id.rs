use derive_more::Deref;

use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct KeywordId(pub &'static str);

#[rustfmt::skip]
impl From<terms::Keyword> for KeywordId {
    fn from(keyword: terms::Keyword) -> Self { keyword.id }
}
