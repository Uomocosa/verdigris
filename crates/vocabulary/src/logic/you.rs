use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The player who controls the spell or ability being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct You;

#[rustfmt::skip]
impl You {
    #[must_use]
    pub fn draw(self, count: u32) -> logic::Effect { self.do_(card_text::draw(count)) }
    #[must_use]
    pub fn discard(self, count: u32) -> logic::Effect { self.do_(card_text::discard(count)) }
    #[must_use]
    pub fn gain_life(self, life: u32) -> logic::Effect { self.do_(card_text::gain_life(life)) }
    #[must_use]
    pub fn lose_life(self, life: u32) -> logic::Effect { self.do_(card_text::lose_life(life)) }
    #[must_use]
    pub fn mill(self, count: u32) -> logic::Effect { self.do_(card_text::mill(count)) }
    #[must_use]
    pub const fn gains_life(self) -> terms::TriggerEvent {
        terms::TriggerEvent::GainLife(logic::Players::You)
    }
    /// "Whenever you cast [a spell]": `(spell & controlled_by(YOU)).provided(CAST)` (601.2a, 601.2i).
    #[must_use]
    pub fn cast(self, spell: logic::Filter) -> terms::TriggerEvent { logic::Players::from(self).cast(spell) }
    #[must_use]
    pub fn get(self, got: impl logic::Gets) -> logic::Effect { self.do_(card_text::get(got)) }
}

#[atomic_delegates]
impl You {
    #[must_use]
    pub fn win_the_game(self) -> terms::EventTemplate {}
}

impl You {
    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        if effect.affected.is_some() {
            effect
        } else {
            logic::Effect {
                affected: Some(self.into()),
                ..effect
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::CAST;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::CREATURE;
    use crate::POISON;
    use crate::YOU;

    use super::You;

    #[test]
    fn test_usage() {
        let effect = YOU.draw(2);
        assert_eq!(effect.kind, terms::EffectKind::Draw(2));
        assert_eq!(
            effect.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
        assert_eq!(effect.target, None);
        assert_eq!(You.discard(2).kind, terms::EffectKind::Discard(2));
        assert_eq!(You.gain_life(1).kind, terms::EffectKind::GainLife(1));
        assert_eq!(You.lose_life(2).kind, terms::EffectKind::LoseLife(2));
        assert_eq!(You.mill(5).kind, terms::EffectKind::Mill(5));
        assert_eq!(
            You.cast(card_text::spell() & !card_text::card_type(CREATURE)),
            (card_text::spell()
                & !card_text::card_type(terms::CardType::Creature)
                & card_text::controlled_by(logic::Players::You))
            .provided(CAST)
        );
        assert_eq!(
            You.gains_life(),
            terms::TriggerEvent::GainLife(logic::Players::You)
        );
        assert_eq!(
            You.win_the_game(),
            terms::EventTemplate::WinGame {
                who: terms::arg_ref::YOU
            }
        );
        assert_eq!(
            YOU.get(3 * POISON).kind,
            terms::EffectKind::Poison(3 * POISON)
        );
        let chained = card_text::draw(1) & card_text::lose_life(1);
        let done = YOU.do_(chained);
        assert_eq!(
            done.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
        let kept = YOU.do_(YOU.draw(1));
        assert_eq!(
            kept.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
    }
}
