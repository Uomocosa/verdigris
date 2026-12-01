use crate::card_text;
use crate::logic;
use crate::terms;
use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;

use crate::events;

/// A replacement effect written 'if ... would ... instead'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Would<E: logic::event::Event> {
    pub filter: logic::Filter,
    pub holder: terms::ArgRef,
    pub when: logic::Condition,
    pub event: PhantomData<E>,
}

impl<E: logic::event::Event> Would<E> {
    #[must_use]
    pub fn of(filter: impl Into<logic::Filter>) -> Self {
        Self {
            filter: filter.into(),
            holder: E::HOLDER,
            when: logic::Condition::True,
            event: PhantomData,
        }
    }

    #[must_use]
    pub fn when(mut self, when: logic::Condition) -> Self {
        if self.when == logic::Condition::True {
            self.when = when;
        } else {
            self.when = self.when & when;
        }
        self
    }

    #[must_use]
    pub fn by(mut self, holder: impl Into<terms::ArgRef>) -> Self {
        self.holder = holder.into();
        self
    }
}

#[atomic_delegates]
impl<E: logic::event::Event> Would<E> {
    #[must_use]
    pub fn instead(self, then: impl Into<terms::Then>) -> terms::Continuous {}
}

impl Would<events::DealDamage> {
    #[must_use]
    pub fn to(mut self, who: impl Into<terms::Subject>) -> Self {
        self.when = self.when & card_text::is(events::DealDamage::RECIPIENT).of(who);
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use crate::OPPONENT;
    use crate::creature;
    use crate::events;

    #[test]
    fn test_usage() {
        let pending: logic::Would<events::Draw> = logic::Would::of(creature());
        assert_eq!(pending.filter, creature());
        assert_eq!(pending.holder, terms::ArgRef::Arg(events::Draw::PLAYER));
        assert_eq!(pending.when, logic::Condition::True);
        let narrowed = pending.when(logic::Condition::StackEmpty);
        assert_eq!(narrowed.when, logic::Condition::StackEmpty);
        let twice = narrowed.when(logic::Condition::StackEmpty);
        assert_eq!(
            twice.when,
            logic::Condition::StackEmpty & logic::Condition::StackEmpty
        );
    }

    #[test]
    fn by_overrides_the_event_holder() {
        assert_eq!(
            events::DealDamage::HOLDER,
            terms::ArgRef::Arg(events::DealDamage::SOURCE)
        );
        let ability = card_text::if_a(creature())
            .would::<events::DealDamage>()
            .by(events::DealDamage::RECIPIENT)
            .instead(vec![terms::EventTemplate::GainLife {
                who: events::DealDamage::RECIPIENT.into(),
                amount: terms::Amount::Fixed(1),
            }]);
        assert!(matches!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                change: terms::Change::Instead { holder, .. },
                ..
            }) if holder == events::DealDamage::RECIPIENT.into()
        ));
    }

    #[test]
    fn to_adds_the_recipient_conjunct() {
        let pending = card_text::if_a(creature()).would::<events::DealDamage>();
        assert_eq!(pending.when, logic::Condition::True);
        let aimed = pending.to(card_text::an(OPPONENT));
        assert_eq!(
            aimed.when,
            logic::Condition::True
                & card_text::is(events::DealDamage::RECIPIENT).of(card_text::an(OPPONENT))
        );
    }
}
