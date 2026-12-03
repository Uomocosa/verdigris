use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// One effect of an ability, with its target, subject and duration. `may` names who decides, as
/// the effect is applied, whether it happens (603.5, 608.2d). `object` is the "that object" slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Effect {
    pub kind: terms::EffectKind,
    pub follow_ups: [Option<terms::EffectKind>; 4],
    pub target: Option<logic::Target>,
    pub affected: Option<terms::Subject>,
    pub duration: terms::Duration,
    pub may: Option<terms::Subject>,
    pub object: Option<terms::ArgRef>,
}

impl std::ops::BitAnd for Effect {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {
        let Self {
            kind,
            follow_ups,
            target,
            affected,
            duration,
            may,
            object,
        } = self;
        match follow_ups {
            [None, second, third, fourth] => Self {
                kind,
                follow_ups: [Some(next.kind), second, third, fourth],
                target,
                affected,
                duration,
                may,
                object,
            },
            [first, None, third, fourth] => Self {
                kind,
                follow_ups: [first, Some(next.kind), third, fourth],
                target,
                affected,
                duration,
                may,
                object,
            },
            [first, second, None, fourth] => Self {
                kind,
                follow_ups: [first, second, Some(next.kind), fourth],
                target,
                affected,
                duration,
                may,
                object,
            },
            [first, second, third, None] => Self {
                kind,
                follow_ups: [first, second, third, Some(next.kind)],
                target,
                affected,
                duration,
                may,
                object,
            },
            _ => {
                Self::assert_chain_has_room(&follow_ups);
                Self {
                    kind,
                    follow_ups,
                    target,
                    affected,
                    duration,
                    may,
                    object,
                }
            }
        }
    }
}

#[atomic_delegates]
impl Effect {
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> Self {}

    #[must_use]
    pub fn affected_by(self, affected: impl Into<terms::Subject>) -> Self {}

    #[must_use]
    pub fn object_from(self, object: impl Into<terms::ArgRef>) -> Self {}

    #[must_use]
    pub fn until_end_of_combat(self) -> Self {}
}

impl Effect {
    pub(crate) fn assert_chain_has_room(follow_ups: &[Option<terms::EffectKind>; 4]) {
        let is_full = matches!(follow_ups, [Some(_), Some(_), Some(_), Some(_)]);
        assert!(
            !is_full,
            "an Effect chain holds at most 4 follow-up effects"
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::card_text::power;

    use crate::terms;

    use crate::POISON;
    use crate::THIS;
    use crate::any_target;

    #[test]
    fn test_usage() {
        let effect = THIS.deals(card_text::damage(3)).to(card_text::target(1, any_target()));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Damage(terms::Amount::Fixed(3))
        );
        assert_eq!(effect.target, Some(card_text::target(1, any_target())));
        let from_power =
            THIS.deals(card_text::damage(power().of(THIS))).to(card_text::target(1, any_target()));
        assert_eq!(
            from_power.kind,
            terms::EffectKind::Damage(terms::Amount::Characteristic(power().of(THIS)))
        );
        let sequence = card_text::draw(2) & card_text::lose_life(2);
        assert_eq!(
            sequence.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(2))
        );
        assert_eq!(
            sequence.follow_ups[0],
            Some(terms::EffectKind::LoseLife(terms::Amount::Fixed(2)))
        );
        let longer = sequence & card_text::get(3 * POISON);
        assert_eq!(
            longer.follow_ups[1],
            Some(terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(3),
            })
        );
        let full = longer & card_text::gain_life(1) & card_text::discard(1);
        assert_eq!(
            full.follow_ups[2],
            Some(terms::EffectKind::GainLife(terms::Amount::Fixed(1)))
        );
        assert_eq!(
            full.follow_ups[3],
            Some(terms::EffectKind::Discard(terms::Amount::Fixed(1)))
        );
    }

    #[test]
    #[should_panic(expected = "an Effect chain holds at most 4 follow-up effects")]
    fn a_fifth_follow_up_overflows_the_chain() {
        let _ = card_text::draw(1)
            & card_text::lose_life(1)
            & card_text::gain_life(1)
            & card_text::mill(1)
            & card_text::discard(1)
            & card_text::get(1 * POISON);
    }
}
