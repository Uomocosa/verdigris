use crate::logic;
use crate::terms;

/// Any instance of the keyword (702.33d).
///
/// A paid read with this instance matches every instance of the id and counts all of
/// them: a spell has been “kicked” if any of its kicker costs was paid, and may be
/// kicked multiple times across its kicker costs.
pub const ANY_INSTANCE: u32 = u32::MAX;

/// 702.33d
///
/// If a spell’s controller declares the intention to pay any of that spell’s kicker
/// costs, that spell has been “kicked.” If a spell has two kicker costs or has multikicker, it may
/// be kicked multiple times. See rule 601.2b.
///
/// # Notes
///
/// Built by `card_text::cost(id)`, read as “[cost] was paid” (`was_paid`) and as “for each time
/// [cost] was paid” (`times_paid`). It reads the object `object`, which is this object (`THIS`)
/// unless a card reads another one: buyback's replacement (702.27a) reads the spell while the
/// event moves that spell, so it sets `object` with `of`. Both answers are the paid marker's own
/// readers, `Condition::PaidAdditionalCost` and `Amount::PaidAdditionalCost`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PaidCost {
    /// The additional cost's id (`terms::AdditionalCost::id`).
    pub id: terms::KeywordId,
    /// Which instance of that keyword's cost is read (702.157b). `0` until the enclosing
    /// keyword's abilities are stamped with the instance
    /// (`Keyword::abilities_with_instance`), as its casting cost is. `ANY_INSTANCE`
    /// reads every instance (702.33d).
    pub instance: u32,
    /// The object whose paid marker is read.
    pub object: terms::ArgRef,
}

impl PaidCost {
    /// Reads every instance of this cost, not one instance's own payment (702.33d).
    #[must_use]
    pub const fn any_instance(mut self) -> Self {
        self.instance = ANY_INSTANCE;
        self
    }

    /// Reads the paid marker of another object than this one.
    #[must_use]
    pub fn of(mut self, object: impl Into<terms::ArgRef>) -> Self {
        self.object = object.into();
        self
    }

    /// “for each time [cost] was paid” (702.157a, 702.33d).
    #[must_use]
    pub const fn times_paid(&self) -> terms::Amount {
        let (id, instance, of) = (self.id, self.instance, self.object);
        terms::Amount::PaidAdditionalCost { id, instance, of }
    }
}

impl PaidCost {
    /// “[cost] was paid” (702.33d): an additional cost with this id, or an alternative cost with
    /// this id (flashback, 702.34a).
    #[must_use]
    pub fn was_paid(&self) -> logic::Condition {
        let (id, instance, of) = (self.id, self.instance, self.object);
        logic::Condition::PaidAdditionalCost(id, instance).of(of)
            | logic::Condition::PaidAlternativeCost(id, instance).of(of)
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use super::PaidCost;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.33a/kicker");
        let paid = PaidCost {
            id,
            instance: 0,
            object: THIS.into(),
        };
        assert_eq!(
            paid.was_paid(),
            logic::Condition::PaidAdditionalCost(id, 0).of(THIS)
                | logic::Condition::PaidAlternativeCost(id, 0).of(THIS)
        );
        assert_eq!(
            paid.clone().of(THIS).times_paid(),
            terms::Amount::PaidAdditionalCost {
                id,
                instance: 0,
                of: THIS.into(),
            }
        );
        assert_eq!(
            paid.clone().any_instance().was_paid(),
            logic::Condition::PaidAdditionalCost(id, terms::ANY_INSTANCE).of(THIS)
                | logic::Condition::PaidAlternativeCost(id, terms::ANY_INSTANCE).of(THIS)
        );
        assert_eq!(
            paid.any_instance().times_paid(),
            terms::Amount::PaidAdditionalCost {
                id,
                instance: terms::ANY_INSTANCE,
                of: THIS.into(),
            }
        );
    }
}
