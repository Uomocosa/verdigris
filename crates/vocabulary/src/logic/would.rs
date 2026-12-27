use crate::card_text;
use crate::logic;
use crate::terms;
use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;

use crate::events;

/// A replacement effect written 'if ... would ... instead'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Would<E: logic::event::Event + logic::RoleSet> {
    pub filter: logic::Filter,
    pub holder: terms::ArgRef,
    pub when: logic::Condition,
    pub event: PhantomData<E>,
}

impl<E: logic::event::Event + logic::RoleSet> Would<E> {
    #[must_use]
    pub fn of(filter: impl Into<logic::Filter>, definition: logic::Definition<E>) -> Self {
        Self {
            filter: filter.into(),
            holder: E::HOLDER,
            when: logic::Condition::from(definition).of(E::HOLDER),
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

    /// “If … would …, … instead”: a bare effect, a `Then`, or a closure over the replaced
    /// event’s roles (`|destroyed| ..`). Not an atomic shell: the delegate macro cannot
    /// carry the impl’s `E` together with the method’s `F, R`.
    #[must_use]
    pub fn instead<F, R>(self, then: F) -> terms::Continuous
    where
        F: FnOnce(E::Handle) -> R,
        E::Handle: Default,
        R: Into<terms::Then>,
    {
        let modification = terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Instead {
                holder: self.holder,
                when: self.when,
                then: then(E::Handle::default()).into(),
            },
        });
        terms::Continuous {
            filter: self.filter,
            as_long_as: None,
            functions_in: None,
            pair: None,
            modification,
        }
    }
}

#[rustfmt::skip]
impl<E: logic::event::Event + logic::RoleSet> Would<E> {
    /// “If … would …”: the condition of the replacement, as `when` writes it.
    #[must_use]
    pub fn if_(self, when: impl Into<logic::Condition>) -> Self { self.when(when.into()) }
}

#[atomic_delegates]
impl<E: logic::event::Event + logic::RoleSet> Would<E> {
    /// Prevention effects “act like ‘shields’ around whatever they’re affecting”: the change is
    /// held by the object or player the damage would be dealt to (616.1's affected object), not
    /// by the event's default holder. (CR 615.1)
    #[must_use]
    pub fn prevent(self, amount: impl Into<terms::Amount>) -> terms::Continuous {}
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

    use crate::DEAL_DAMAGE;
    use crate::DRAW_FROM_EMPTY_LIBRARY;
    use crate::OPPONENT;
    use crate::creature;
    use crate::events;

    #[test]
    fn test_usage() {
        let draw: logic::Definition<events::Draw> = logic::Definition::event::<events::Draw>();
        let pending: logic::Would<events::Draw> = logic::Would::of(creature(), draw.clone());
        assert_eq!(pending.filter, creature());
        assert_eq!(pending.holder, terms::ArgRef::Arg(events::Draw::PLAYER));
        assert_eq!(
            pending.when,
            logic::Condition::from(draw.clone()).of(events::Draw::HOLDER)
        );
        let narrowed = pending.when(logic::Condition::StackEmpty);
        assert_eq!(
            narrowed.when,
            logic::Condition::from(draw.clone()).of(events::Draw::HOLDER)
                & logic::Condition::StackEmpty
        );
        let twice = narrowed.when(logic::Condition::StackEmpty);
        assert_eq!(
            twice.when,
            (logic::Condition::from(draw).of(events::Draw::HOLDER) & logic::Condition::StackEmpty)
                & logic::Condition::StackEmpty
        );
        let conditional =
            logic::Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY).if_(logic::Condition::StackEmpty);
        assert_eq!(
            conditional.when,
            logic::Condition::from(DRAW_FROM_EMPTY_LIBRARY)
                .of(events::DrawFromEmptyLibrary::HOLDER)
                & logic::Condition::StackEmpty
        );
    }

    #[test]
    fn by_overrides_the_event_holder() {
        assert_eq!(
            events::DealDamage::HOLDER,
            terms::ArgRef::Arg(events::DealDamage::SOURCE)
        );
        let ability = card_text::if_a(creature())
            .would(DEAL_DAMAGE)
            .by(events::DealDamage::RECIPIENT)
            .instead(|dealt| card_text::gain_life(1).affected_by(dealt.recipient()));
        assert!(matches!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                change: terms::Change::Instead { holder, .. },
                ..
            }) if holder == events::DealDamage::RECIPIENT.into()
        ));
    }

    #[test]
    fn instead_closure_reads_the_replaced_events_roles() {
        let ability = logic::Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY)
            .instead(|drawn| card_text::win_the_game().affected_by(drawn.player()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::from(DRAW_FROM_EMPTY_LIBRARY)
                        .of(events::DrawFromEmptyLibrary::HOLDER),
                    then: terms::Then::Effects(vec![card_text::win_the_game().affected_by(
                        terms::ArgRef::TriggerArg(events::DrawFromEmptyLibrary::PLAYER)
                    )]),
                },
            })
        );
    }

    #[test]
    fn instead_bare_effect_is_not_optional() {
        let ability = logic::Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY)
            .instead(card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER));
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::from(DRAW_FROM_EMPTY_LIBRARY)
                        .of(events::DrawFromEmptyLibrary::HOLDER),
                    then: terms::Then::Effects(vec![
                        card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER)
                    ]),
                },
            })
        );
    }

    #[test]
    fn to_adds_the_recipient_conjunct() {
        let pending = card_text::if_a(creature()).would(DEAL_DAMAGE);
        assert_eq!(
            pending.when,
            logic::Condition::from(DEAL_DAMAGE).of(events::DealDamage::HOLDER)
        );
        let aimed = pending.to(card_text::an(OPPONENT));
        assert_eq!(
            aimed.when,
            logic::Condition::from(DEAL_DAMAGE).of(events::DealDamage::HOLDER)
                & card_text::is(events::DealDamage::RECIPIENT).of(card_text::an(OPPONENT))
        );
    }
}
