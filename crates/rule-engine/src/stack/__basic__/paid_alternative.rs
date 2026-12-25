use vocabulary::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaidAlternative {
    InWorld,
    Settled(Option<(terms::KeywordId, u32)>),
}
