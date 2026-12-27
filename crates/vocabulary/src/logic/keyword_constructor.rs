use crate::logic;
use crate::terms;

/// A keyword constructor as written on a card (`backup`, `vigilance`), read for its id.
///
/// `Args` is the constructor's argument shape (`()` for none, `(A,)` for one
/// argument, and so on): it lets a plain fn item (`backup`) satisfy the trait
/// through a generic bound, which a plain `fn() -> Keyword` parameter type
/// cannot, because the fn item does not coerce there. The constructor is called
/// with a default argument for each parameter, so this covers the constructor
/// shapes keywords have: no parameters, or parameters that are counts or costs
/// (`backup`'s `i32`, a cost's `logic::Cost`). A `Keyword` value itself carries
/// the `()` marker.
pub trait KeywordConstructor<Args> {
    #[must_use]
    fn keyword_id(self) -> terms::KeywordId;
}

impl KeywordConstructor<()> for logic::Keyword {
    fn keyword_id(self) -> terms::KeywordId {
        self.id
    }
}

impl<F> KeywordConstructor<()> for F
where
    F: Fn() -> logic::Keyword,
{
    fn keyword_id(self) -> terms::KeywordId {
        self().id
    }
}

impl<A, F> KeywordConstructor<(A,)> for F
where
    A: Default,
    F: Fn(A) -> logic::Keyword,
{
    fn keyword_id(self) -> terms::KeywordId {
        self(A::default()).id
    }
}

impl<A, B, F> KeywordConstructor<(A, B)> for F
where
    A: Default,
    B: Default,
    F: Fn(A, B) -> logic::Keyword,
{
    fn keyword_id(self) -> terms::KeywordId {
        self(A::default(), B::default()).id
    }
}

impl<A, B, C, F> KeywordConstructor<(A, B, C)> for F
where
    A: Default,
    B: Default,
    C: Default,
    F: Fn(A, B, C) -> logic::Keyword,
{
    fn keyword_id(self) -> terms::KeywordId {
        self(A::default(), B::default(), C::default()).id
    }
}

#[cfg(test)]
mod tests {
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::KeywordConstructor;

    #[test]
    fn test_usage() {
        assert_eq!(
            keywords::vigilance.keyword_id(),
            terms::KeywordId("702.20/vigilance")
        );
        assert_eq!(
            keywords::backup.keyword_id(),
            terms::KeywordId("702.165/backup"),
            "a constructor with a count parameter, called with its default"
        );
        assert_eq!(
            keywords::backup(3).keyword_id(),
            terms::KeywordId("702.165/backup"),
            "a keyword instance names its own id, whatever its parameters"
        );
        let keyword: fn(i32) -> logic::Keyword = keywords::backup;
        assert_eq!(keyword.keyword_id(), terms::KeywordId("702.165/backup"));
    }
}
