use crate::logic;
use crate::terms;

/// What a reveal names (701.20a): a number of cards shown as a permanent enters
/// (702.38a amplify), or one named object shown (`reveal(THIS)` in a cost).
///
/// One word, one verb: `card_text::reveal(..)` reads either.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RevealTarget {
    Entering(terms::AnyNumberOf),
    Object(logic::EffectSubject),
}

impl From<terms::AnyNumberOf> for RevealTarget {
    fn from(cards: terms::AnyNumberOf) -> Self {
        Self::Entering(cards)
    }
}

impl From<terms::This> for RevealTarget {
    fn from(this: terms::This) -> Self {
        Self::Object(logic::EffectSubject::from(this))
    }
}

impl From<terms::ArgRef> for RevealTarget {
    fn from(reference: terms::ArgRef) -> Self {
        Self::Object(logic::EffectSubject::from(reference))
    }
}

impl From<logic::Found> for RevealTarget {
    fn from(found: logic::Found) -> Self {
        Self::Object(logic::EffectSubject::from(found.objects()))
    }
}

impl From<logic::EffectSubject> for RevealTarget {
    fn from(subject: logic::EffectSubject) -> Self {
        Self::Object(subject)
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::RevealTarget;

    #[test]
    fn test_usage() {
        let entering: RevealTarget = terms::AnyNumberOf {
            filter: card_text::card(),
        }
        .into();
        assert_eq!(
            entering,
            RevealTarget::Entering(terms::AnyNumberOf {
                filter: card_text::card(),
            })
        );
        let shown: RevealTarget = THIS.into();
        assert_eq!(
            shown,
            RevealTarget::Object(logic::EffectSubject::from(THIS))
        );
    }
}
