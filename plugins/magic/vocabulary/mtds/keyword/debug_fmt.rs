use crate::logic;

pub fn debug_fmt(
    keyword: &logic::Keyword,
    formatter: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    formatter
        .debug_struct("Keyword")
        .field("id", &keyword.id)
        .field("abilities", &keyword.abilities)
        .finish_non_exhaustive()
}

// no test_usage necessary
