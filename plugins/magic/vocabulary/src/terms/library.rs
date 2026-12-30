use crate::terms;

/// One player's library, as card text names it (400.1).
///
/// A library is not a plain `Zone`: `put(..).into(..)` takes a `Zone`, so a put into a library
/// cannot be written without a position; the words that take a library (`on_top_of`,
/// `on_bottom_of`, `shuffle(..).into(..)`) take this type. Code that needs the plain zone
/// converts explicitly with `.into()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Library {
    pub of: terms::Subject,
}

#[rustfmt::skip]
impl From<terms::Library> for terms::Zone { fn from(library: terms::Library) -> Self { Self::Owned { name: terms::OwnedZoneName::new(terms::ZoneName::Library), of: library.of } } }

// no test_usage necessary
