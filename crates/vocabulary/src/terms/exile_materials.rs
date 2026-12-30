use crate::logic;

/// The materials exiled to pay a craft activation cost (702.167a).
///
/// The objects exiled from among permanents the activator controls and/or cards in the
/// activator's graveyard as part of the activation cost ("Craft with [materials] [cost]").
/// `filter` is the printed description of the materials; rule 702.167b says a description
/// using only a card type or subtype (without the word "card") refers to either kind of
/// object, so the engine pairs the filter with each zone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ExileMaterials {
    pub minimum: u32,
    /// `None` is an unbounded “one or more”: no printed maximum.
    pub maximum: Option<u32>,
    pub filter: Box<logic::Filter>,
}

impl ExileMaterials {
    /// “Craft with [one material]”: exactly one object ("Exile another artifact you control or
    /// an artifact card from your graveyard", the reminder text of 702.167a).
    #[must_use]
    pub fn exactly(count: u32, filter: logic::Filter) -> Self {
        Self {
            minimum: count,
            maximum: Some(count),
            filter: Box::new(filter),
        }
    }

    /// Craft with one or more materials: any positive number of objects (702.167a; the
    /// mix of permanents and graveyard cards is the activator's choice, and for two or more
    /// materials they may be split between the zones, as the 2023-11-10 ruling says).
    /// The most materials this cost can be paid with: the printed maximum, or the
    /// minimum for an unbounded “one or more”.
    #[must_use]
    pub const fn count(&self) -> u32 {
        match self.maximum {
            Some(maximum) => maximum,
            None => self.minimum,
        }
    }

    #[must_use]
    pub fn one_or_more(filter: logic::Filter) -> Self {
        Self {
            minimum: 1,
            maximum: None,
            filter: Box::new(filter),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::artifact;

    use super::ExileMaterials;

    #[test]
    fn test_usage() {
        let one = ExileMaterials::exactly(1, artifact());
        assert_eq!(one.minimum, 1);
        assert_eq!(one.maximum, Some(1));
        let many = ExileMaterials::one_or_more(artifact());
        assert_eq!(many.minimum, 1);
        assert_eq!(many.maximum, None);
        assert_eq!(one.count(), 1);
        assert_eq!(many.count(), 1);
    }
}
