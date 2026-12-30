use magic_vocabulary::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaidAdditional<'a> {
    InWorld,
    Settled(&'a [(terms::KeywordId, u32)]),
}
