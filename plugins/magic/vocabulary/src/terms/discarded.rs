use crate::logic;
use crate::terms;

/// What a discard names.
///
/// A number of cards, or a number chosen from a filter (702.81a retrace:
/// discarding a land card). The filter is honoured when the discard is paid
/// as a cost; as an effect only the count is carried, because
/// `EffectKind::Discard` has no filter.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Discarded {
    Count(terms::Amount),
    Chosen(terms::Selection),
    /// One named card (`discard(THIS)`): as an effect it discards that one card,
    /// as a cost it is the source itself.
    These(logic::EffectSubject),
}

impl From<terms::This> for Discarded {
    fn from(this: terms::This) -> Self {
        Self::These(logic::EffectSubject::from(this))
    }
}

impl From<terms::ArgRef> for Discarded {
    fn from(reference: terms::ArgRef) -> Self {
        Self::These(logic::EffectSubject::from(reference))
    }
}

impl From<logic::EffectSubject> for Discarded {
    fn from(subject: logic::EffectSubject) -> Self {
        Self::These(subject)
    }
}

impl From<terms::Amount> for Discarded {
    fn from(count: terms::Amount) -> Self {
        Self::Count(count)
    }
}

impl From<terms::Selection> for Discarded {
    fn from(selection: terms::Selection) -> Self {
        Self::Chosen(selection)
    }
}

impl From<u32> for Discarded {
    fn from(count: u32) -> Self {
        Self::Count(terms::Amount::Fixed(count))
    }
}

impl From<i32> for Discarded {
    fn from(count: i32) -> Self {
        Self::Count(terms::Amount::Fixed(
            u32::try_from(count).unwrap_or_default(),
        ))
    }
}

impl Discarded {
    #[must_use]
    pub fn amount(&self) -> terms::Amount {
        match self {
            Self::Count(count) => count.clone(),
            Self::Chosen(selection) => selection.count.clone(),
            Self::These(_) => terms::Amount::Fixed(1),
        }
    }

    #[must_use]
    pub fn filter(&self) -> logic::Filter {
        match self {
            Self::Count(_) | Self::These(_) => {
                logic::Filter::from_condition(logic::Condition::True)
            }
            Self::Chosen(selection) => selection.filter.clone(),
        }
    }

    #[must_use]
    pub const fn fixed_count(&self) -> Option<u32> {
        match self {
            Self::Count(terms::Amount::Fixed(count)) => Some(*count),
            Self::Chosen(selection) => selection.fixed_count(),
            Self::These(_) => Some(1),
            Self::Count(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::{land, one};
    use crate::terms;

    use super::Discarded;

    #[test]
    fn test_usage() {
        let count: Discarded = 2.into();
        assert_eq!(count.amount(), terms::Amount::Fixed(2));
        assert_eq!(count.fixed_count(), Some(2));
        let chosen = Discarded::from(one(land()));
        assert_eq!(chosen.amount(), terms::Amount::Fixed(1));
        assert_eq!(chosen.filter(), land());
        assert_eq!(chosen.fixed_count(), Some(1));
    }
}
