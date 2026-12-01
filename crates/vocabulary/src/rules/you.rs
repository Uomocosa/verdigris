use crate::card_text;
use crate::logic;
use crate::logic::Gets;
use crate::rules;
use crate::terms;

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
    pub const fn win_the_game(self) -> rules::EventTemplate {
        rules::EventTemplate::WinGame { who: rules::YOU }
    }
    #[must_use]
    pub const fn gains_life(self) -> terms::TriggerEvent {
        terms::TriggerEvent::GainLife(rules::Players::You)
    }
    #[must_use]
    pub fn get(self, got: impl Gets) -> logic::Effect { self.do_(card_text::get(got)) }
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
    use crate::card_text;
    use crate::terms;

    use crate::POISON;
    use crate::YOU;
    use crate::rules;

    use super::You;

    #[test]
    fn test_usage() {
        let effect = YOU.draw(2);
        assert_eq!(effect.kind, terms::EffectKind::Draw(2));
        assert_eq!(effect.affected, Some(rules::Subject::One(rules::YOU)));
        assert_eq!(effect.target, None);
        assert_eq!(You.discard(2).kind, terms::EffectKind::Discard(2));
        assert_eq!(You.gain_life(1).kind, terms::EffectKind::GainLife(1));
        assert_eq!(You.lose_life(2).kind, terms::EffectKind::LoseLife(2));
        assert_eq!(You.mill(5).kind, terms::EffectKind::Mill(5));
        assert_eq!(
            You.gains_life(),
            crate::terms::TriggerEvent::GainLife(rules::Players::You)
        );
        assert_eq!(
            You.win_the_game(),
            rules::EventTemplate::WinGame { who: rules::YOU }
        );
        assert_eq!(
            YOU.get(3 * POISON).kind,
            terms::EffectKind::Poison(3 * POISON)
        );
        let chained = card_text::draw(1) & card_text::lose_life(1);
        let done = YOU.do_(chained);
        assert_eq!(done.affected, Some(rules::Subject::One(rules::YOU)));
        let kept = YOU.do_(YOU.draw(1));
        assert_eq!(kept.affected, Some(rules::Subject::One(rules::YOU)));
    }
}
