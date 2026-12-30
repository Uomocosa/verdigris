/// 607.1: which linked pair of abilities an effect came from. An object's ability list numbers its
/// pairs in order (`with_keyword_abilities`), so two pairs on one object never share a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct LinkPair(pub u32);
