use crate::terms;
use std::sync::Arc;

use atomic_delegate_macros::{atomic_delegate, atomic_delegates};

use crate::logic::keyword_params::KeywordParams;

type KeywordAbilities = Arc<
    dyn Fn(&dyn KeywordParams, Option<&terms::CardText>) -> Vec<terms::Modification> + Send + Sync,
>;

/// 702.1.
///
/// Most abilities describe exactly what they do in the card’s rules text. Some, though, are very
/// common or would require too much space to define on the card. In these cases, the object lists
/// only the name of the ability as a “keyword”; sometimes reminder text summarizes the game rule.
#[derive(Clone)]
pub struct Keyword {
    pub id: terms::KeywordId,
    pub(crate) params: Arc<dyn KeywordParams>,
    pub(crate) abilities: KeywordAbilities,
    pub(crate) redundant: bool,
    /// The text of the card this keyword was read from, and this ability's position
    /// in it, attached by `CardDefinition::keywords` when the keywords are read.
    /// Not a parameter: it plays no part in equality, so `backup(1) == backup(1)`
    /// however the text differs. `None` for a keyword gained by an effect, whose
    /// abilities then read an empty text.
    pub(crate) card_text: Option<terms::CardText>,
}

impl Keyword {
    #[must_use]
    pub fn from_plain(id: terms::KeywordId, abilities: fn() -> Vec<terms::Modification>) -> Self {
        Self {
            id,
            params: Arc::new(()),
            abilities: Arc::new(move |_, _| abilities()),
            redundant: false,
            card_text: None,
        }
    }

    /// Marks a keyword whose rule says multiple instances on the same object are redundant
    /// (702.9c), so a second equal instance is not kept. Every other keyword counts each instance
    /// separately (113.2c).
    #[must_use]
    pub const fn redundant(mut self) -> Self {
        self.redundant = true;
        self
    }

    #[must_use]
    pub fn from_params<P>(
        id: terms::KeywordId,
        params: P,
        abilities: fn(&P, Option<&terms::CardText>) -> Vec<terms::Modification>,
    ) -> Self
    where
        P: KeywordParams + Clone,
    {
        Self {
            id,
            params: Arc::new(params),
            abilities: Arc::new(move |params: &dyn KeywordParams, card_text| {
                params
                    .as_any()
                    .downcast_ref::<P>()
                    .map_or_else(Vec::new, |params| abilities(params, card_text))
            }),
            redundant: false,
            card_text: None,
        }
    }

    /// A keyword whose data is all it says, with no abilities of its own (backup, morph).
    #[must_use]
    pub fn from_data<P>(id: terms::KeywordId, params: P) -> Self
    where
        P: KeywordParams + Clone,
    {
        Self::from_params(id, params, |_, _| Vec::new())
    }
}

#[rustfmt::skip]
impl PartialEq for Keyword {
    fn eq(&self, other: &Self) -> bool { self.id == other.id && self.params.dyn_eq(other.params.as_ref()) }
}

impl Eq for Keyword {}

impl std::hash::Hash for Keyword {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.params.dyn_hash(state);
    }
}

impl std::fmt::Debug for Keyword {
    #[atomic_delegate(Keyword, Debug)]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {}
}

#[atomic_delegates]
impl Keyword {
    /// This keyword's abilities as its `instance`-th instance of this keyword id on one
    /// object (702.157b): the instance is stamped onto its casting cost and onto every
    /// `cost_of(ID)` read inside its abilities, so each instance is paid and read separately.
    /// `abilities()` is instance 0. Callers expanding an object's keyword list number the
    /// instances in list order (printed first, granted after).
    #[must_use]
    pub fn abilities_with_instance(&self, instance: u32) -> Vec<terms::Modification> {}

    /// The alternative casting cost this keyword instance grants (118.9), from its ability
    /// (`Modification::Cost`) or, for a keyword not yet written as an ability, from
    /// its data (`ActionCost`, or the cast carried by plot, foretell or
    /// impending). One place turns both sources into the same data.
    #[must_use]
    pub fn alternative_cost(&self) -> Option<terms::ActionCost> {}

    /// `alternative_cost` for this keyword's `instance`-th instance on one object.
    #[must_use]
    pub fn alternative_cost_with_instance(&self, instance: u32) -> Option<terms::ActionCost> {}

    /// The additional casting cost this keyword instance grants (118.8), from its ability
    /// (`Modification::Cost`) or, for a keyword not yet written as an ability, from
    /// its data (`ActionCost`).
    /// `additional_cost` for this keyword's `instance`-th instance on one object.
    #[must_use]
    pub fn additional_cost_with_instance(&self, instance: u32) -> Option<terms::ActionCost> {}

    /// These keywords with each one's instance number among the keywords sharing
    /// its id, in list order (702.157b: the second squad on one object is instance
    /// 1). The one place instances are numbered: every reader of a keyword list
    /// (printed, gained, or layered) numbers it here, so a cost paid for one
    /// instance is read back for the same instance everywhere.
    #[must_use]
    pub fn instances_in_order(keywords: Vec<Keyword>) -> Vec<(Keyword, u32)> {}
}

#[rustfmt::skip]
impl Keyword {
    #[must_use] pub fn abilities(&self) -> Vec<terms::Modification> { self.abilities_with_instance(0) }

    #[must_use] pub fn additional_cost(&self) -> Option<terms::ActionCost> { self.additional_cost_with_instance(0) }

    /// True when a second equal instance of this keyword is redundant and not kept (702.9c).
    #[must_use]
    pub const fn is_redundant(&self) -> bool { self.redundant }

    #[must_use]
    pub fn params<P: 'static>(&self) -> Option<&P> { self.params.as_any().downcast_ref::<P>() }
}

impl Keyword {
    /// Attaches the text of the card this keyword was read from, with this ability's
    /// position in it, so the keyword's abilities read their card's text (702.165a
    /// backup). Called by `CardDefinition::keywords` on every read, from the object's
    /// current definition; a keyword gained by an effect keeps no text. Never part of
    /// equality or hashing.
    #[must_use]
    pub(crate) fn with_card_text(mut self, card_text: terms::CardText) -> Self {
        self.card_text = Some(card_text);
        self
    }

    /// This keyword with its attached text trimmed to the abilities still on the
    /// object (`CardText::still_on`): the layers call this with the object's current
    /// keywords after ability-removing effects (613.1f) have applied, before expanding
    /// keyword abilities. A keyword gained by an effect has no text to trim.
    #[must_use]
    pub fn with_present_text(mut self, present: &[Self]) -> Self {
        if let Some(text) = &self.card_text {
            self.card_text = Some(text.still_on(present));
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::terms;

    use super::Keyword;

    #[test]
    fn test_usage() {
        let plain = Keyword::from_plain(terms::KeywordId("test/plain"), Vec::new);
        assert_eq!(plain.id, terms::KeywordId("test/plain"));
        assert_eq!(plain.abilities(), Vec::new());
        assert_eq!(plain.params::<()>(), Some(&()));
        let prowl = keywords::prowl(cost![2, U]);
        let stamped = prowl.abilities();
        assert_eq!(stamped.len(), 1);
        assert_eq!(prowl.additional_cost(), None);
        let kicker = keywords::kicker(cost![1, U]);
        assert_eq!(
            kicker.additional_cost(),
            Some(terms::ActionCost::optional(
                terms::KeywordId("702.33a/kicker"),
                cost![1, U],
            ))
        );
    }
}
