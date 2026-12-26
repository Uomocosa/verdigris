use crate::terms;

#[must_use]
pub const fn remove_all(_brackets: terms::InSquareBrackets) -> terms::TextChangeKind {
    terms::TextChangeKind::RemoveAllInSquareBrackets
}
