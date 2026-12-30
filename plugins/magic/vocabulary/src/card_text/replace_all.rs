use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReplaceAll;

#[rustfmt::skip]
impl ReplaceAll {
    #[must_use]
    pub const fn with(self, _each: terms::EachWord) -> terms::TextChangeKind { terms::TextChangeKind::ReplaceAllTargetWithEach }
}

#[must_use]
pub const fn replace_all(_target: terms::TargetWord) -> ReplaceAll {
    ReplaceAll
}
