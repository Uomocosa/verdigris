use crate::logic;
use crate::terms;

/// The choice a keyword made as its permanent entered, recorded under the keyword's id
/// (614.12a), as paid costs are recorded under theirs (702.33d).
///
/// Built by `card_text::entering_choice(id)`, read as the number chosen (`count`, 702.82b:
/// “the number of creatures it devoured”) and as whether the choice put a nonzero number
/// (`was_made`, 702.104b: tribute was paid). It reads the object `object`, which is this
/// object (`THIS`) unless a card reads another one. The record is written on the entering
/// object when the choice is answered and read on the permanent it becomes (400.7): both
/// answers follow the same `LeftZone` lookup a paid cost does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnteringChoiceMade {
    /// The keyword id the choice was recorded under.
    pub id: terms::KeywordId,
    /// Which instance of that keyword's choice is read (702.157b). `0` until the enclosing
    /// keyword's abilities are stamped with the instance
    /// (`Keyword::abilities_with_instance`), as its entering choice is. `ANY_INSTANCE`
    /// reads every instance.
    pub instance: u32,
    /// The object whose entering-choice record is read.
    pub object: terms::ArgRef,
}

impl EnteringChoiceMade {
    /// Reads every instance of this choice, not one instance's own.
    #[must_use]
    pub const fn any_instance(mut self) -> Self {
        self.instance = terms::ANY_INSTANCE;
        self
    }

    /// Reads the entering-choice record of another object than this one.
    #[must_use]
    pub fn of(mut self, object: impl Into<terms::ArgRef>) -> Self {
        self.object = object.into();
        self
    }

    /// The number the choice put (702.82b: “for each creature it devoured”).
    #[must_use]
    pub const fn count(&self) -> terms::Amount {
        let (id, instance, of) = (self.id, self.instance, self.object);
        terms::Amount::EnteringChoiceCount { id, instance, of }
    }
}

impl EnteringChoiceMade {
    /// The choice was made and put a nonzero number (702.104b: tribute was paid, so the
    /// creature entered with the counters).
    #[must_use]
    pub fn was_made(&self) -> logic::Condition {
        let (id, instance, of) = (self.id, self.instance, self.object);
        logic::Condition::EnteringChoiceMade(id, instance).of(of)
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use super::EnteringChoiceMade;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.104/tribute");
        let made = EnteringChoiceMade {
            id,
            instance: 0,
            object: THIS.into(),
        };
        assert_eq!(
            made.was_made(),
            logic::Condition::EnteringChoiceMade(id, 0).of(THIS)
        );
        assert_eq!(
            made.clone().of(THIS).count(),
            terms::Amount::EnteringChoiceCount {
                id,
                instance: 0,
                of: THIS.into(),
            }
        );
        assert_eq!(
            made.clone().any_instance().was_made(),
            logic::Condition::EnteringChoiceMade(id, terms::ANY_INSTANCE).of(THIS)
        );
        assert_eq!(
            made.any_instance().count(),
            terms::Amount::EnteringChoiceCount {
                id,
                instance: terms::ANY_INSTANCE,
                of: THIS.into(),
            }
        );
    }
}
