use crate::card_text;
use crate::logic;
use crate::terms;

/// The result of an effect that created objects: the objects it put onto the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Created;

#[rustfmt::skip]
impl Created {
    /// The created objects as a reference a following effect can name.
    #[must_use]
    pub const fn tokens(&self) -> terms::ArgRef { terms::ArgRef::Created }

    /// 702.101a: “the total life lost this way” by the effect this follows, for a follow-up
    /// that gains that much life itself.
    #[must_use]
    pub const fn total(&self) -> terms::Amount { terms::Amount::LifeLostByPreviousEffect }

    /// The created objects gain the ability (611.2a).
    pub fn gain(self, ability: impl Into<logic::Ability>) -> logic::Lasting {
        self.tokens().gain(ability)
    }

    /// The created objects attack this turn if able (508.1d).
    pub fn must_attack(self) -> logic::Lasting {
        self.tokens().must_attack()
    }

    /// The created objects attack the named player this turn if able (508.1d, 702.141a).
    pub fn must_attack_player(self, defender: terms::ArgRef) -> logic::Lasting {
        self.tokens().must_attack_player(defender)
    }

    /// The created objects become the designation (702.185a: the exiled permanent
    /// becomes “warped”).
    pub fn becomes<B: logic::Becomes<Self>>(self, what: B) -> B::Output {
        what.becomes(self)
    }

    /// The created objects are related to the named object under the designation
    /// (702.99b: the exiled card “encoded on” the chosen creature), as the free
    /// `linked(created, ..)` wrote it.
    pub fn related_to(
        self,
        to: impl Into<terms::ArgRef>,
        designation: terms::Designation,
    ) -> logic::Effect {
        card_text::linked(self, to, designation)
    }
}

/// 400.7j: a following part of the effect finds the object the effect moved, so the created
/// objects are named by the bare value.
#[rustfmt::skip]
impl From<Created> for terms::ArgRef {
    fn from(_: Created) -> Self { Self::Created }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Created.tokens(), terms::ArgRef::Created);
        assert_eq!(
            logic::Created.total(),
            terms::Amount::LifeLostByPreviousEffect
        );
        let designation = terms::Designation("702.99/encoded");
        assert_eq!(
            logic::Created.related_to(terms::ArgRef::Chosen, designation),
            crate::card_text::linked(logic::Created, terms::ArgRef::Chosen, designation)
        );
        let warped = terms::Designation("702.185b/warped");
        assert_eq!(
            logic::Created.becomes(warped),
            crate::card_text::becomes(warped).object_from(logic::Created)
        );
        assert_eq!(
            logic::Created.must_attack(),
            logic::Created.tokens().must_attack()
        );
    }
}
