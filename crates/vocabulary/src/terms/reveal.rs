use crate::terms;

/// Revealing cards chosen from `cards`. Revealing changes no game state by itself; the
/// reveal is what the entering choice of 702.38a asks for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reveal {
    pub cards: terms::AnyNumberOf,
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::Reveal;

    #[test]
    fn test_usage() {
        let reveal = Reveal {
            cards: terms::AnyNumberOf {
                filter: logic::Filter::card(),
            },
        };
        assert_eq!(reveal.cards.filter, logic::Filter::card());
    }
}
