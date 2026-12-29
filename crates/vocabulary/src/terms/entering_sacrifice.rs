use crate::logic;
use crate::terms;

/// `sacrifice(any_number_of(..))` as an entering choice (702.82a/c devour).
///
/// The sacrifice is the choice made as the permanent enters (614.12a), read back as
/// `EnteringChoice::Sacrifice`, as `reveal(any_number_of(..))` reads as
/// `EnteringChoice::Reveal` (702.38a amplify). It has no ordinary-effect form: written
/// as an effect it does not compile, instead of silently doing nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnteringSacrifice {
    pub cards: terms::AnyNumberOf,
}

impl From<terms::AnyNumberOf> for EnteringSacrifice {
    fn from(cards: terms::AnyNumberOf) -> Self {
        Self { cards }
    }
}

#[rustfmt::skip]
impl logic::May for EnteringSacrifice {
    type Output = Self;

    fn may_by(self, _who: logic::You) -> Self { self }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::EnteringSacrifice;

    #[test]
    fn test_usage() {
        let sacrifice = EnteringSacrifice {
            cards: terms::AnyNumberOf {
                filter: card_text::creature(),
            },
        };
        assert_eq!(
            sacrifice.cards,
            terms::AnyNumberOf {
                filter: card_text::creature()
            }
        );
        assert_eq!(logic::May::may_by(sacrifice.clone(), logic::You), sacrifice);
    }
}
