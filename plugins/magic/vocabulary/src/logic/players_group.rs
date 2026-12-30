use derive_more::Deref;

use crate::card_text;
use crate::logic;
use crate::terms;

/// Every player named by a player word (`YOU`, `OPPONENT`, `PLAYER`): what
/// `all(..)` and `each(..)` name when handed one. The two words are synonyms.
///
/// Players are not objects (109.4 has no player controller, and a player is no
/// permanent): a players group has no object change and no object verb takes
/// it. Its one-shot effects name the players as the affected subject; its
/// ongoing changes are the same `Continuous` an objects group builds, over
/// the filter that asks “is one of these players”, and a time word after one
/// makes it an effect on those players.
///
/// ```compile_fail
/// use magic_vocabulary::{card_text, OPPONENT, pt};
/// let _ = card_text::all(OPPONENT).get(pt!(+1, +1));
/// ```
///
/// ```compile_fail
/// use magic_vocabulary::{card_text, OPPONENT};
/// let _ = card_text::destroy(card_text::all(OPPONENT));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct PlayersGroup(pub logic::Players);

#[rustfmt::skip]
impl PlayersGroup {
    fn objects(&self) -> logic::ObjectsGroup {
        logic::ObjectsGroup(logic::Filter::from(**self))
    }
}

impl PlayersGroup {
    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        if effect.affected.is_some() {
            effect
        } else {
            logic::Effect {
                affected: Some(terms::Subject::Each(*self)),
                ..effect
            }
        }
    }
}

#[rustfmt::skip]
impl PlayersGroup {
    #[must_use]
    pub fn draw(self, count: impl Into<terms::Amount>) -> logic::Effect {
        self.do_(card_text::draw(count))
    }

    #[must_use]
    pub fn discard(self, count: impl Into<terms::Amount>) -> logic::Effect {
        self.do_(card_text::discard(terms::Discarded::Count(count.into())).into())
    }

    #[must_use]
    pub fn gain_life(self, life: impl Into<terms::Amount>) -> logic::Effect {
        self.do_(card_text::gain_life(life))
    }

    #[must_use]
    pub fn lose_life(self, life: impl Into<terms::Amount>) -> card_text::LoseLifeEffect {
        self.do_(card_text::lose_life(life)).into()
    }

    #[must_use]
    pub fn mill(self, count: impl Into<terms::Amount>) -> logic::Effect {
        self.do_(card_text::mill(count))
    }

    #[must_use]
    pub fn sacrifice(
        self,
        what: impl card_text::SacrificeArg<Output = logic::CostOrEffect>,
    ) -> logic::Effect {
        self.do_(card_text::sacrifice(what).into())
    }

    #[must_use]
    pub fn win_the_game(self) -> logic::Effect {
        self.do_(card_text::win_the_game())
    }

    #[must_use]
    pub fn gain(&self, ability: impl Into<logic::Ability>) -> terms::Continuous {
        self.objects().gain(ability)
    }

    #[must_use]
    pub fn cast_spells_as_though_they_had_flash(&self) -> terms::Continuous {
        self.objects().cast_spells_as_though_they_had_flash()
    }

    #[must_use]
    pub fn cant_lose_the_game(&self) -> terms::Continuous {
        self.objects().cant_lose_the_game()
    }

    #[must_use]
    pub fn cant<E: logic::event::Event>(
        &self,
        subject: impl logic::CantSubject<E>,
    ) -> terms::Continuous {
        self.objects().cant(subject)
    }

    #[must_use]
    pub fn cant_win_the_game(&self) -> terms::Continuous {
        self.objects().cant_win_the_game()
    }

    #[must_use]
    pub fn dont_lose_unspent_mana(&self) -> terms::Continuous {
        self.objects().dont_lose_unspent_mana()
    }

    #[must_use]
    pub fn as_though(
        &self,
        restriction: logic::RestrictionId,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
        self.objects().as_though(restriction, holder)
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: logic::RestrictionId,
        alternative: logic::Condition,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
        self.objects().allow(restriction, alternative, holder)
    }

    #[must_use]
    pub fn restriction<E: logic::event::Event>(
        &self,
        holder: impl Into<terms::ArgRef>,
        requirement: logic::Condition,
    ) -> terms::Continuous {
        self.objects().restriction::<E>(holder, requirement)
    }

    #[must_use]
    pub fn requirement<E: logic::event::Event>(&self) -> terms::Continuous {
        self.objects().requirement::<E>()
    }

    #[must_use]
    pub fn skip<E: logic::event::Event>(&self) -> terms::Continuous {
        self.objects().skip::<E>()
    }

    #[must_use]
    pub fn perform<E: logic::event::Event>(&self) -> terms::Continuous {
        self.objects().perform::<E>()
    }

    #[must_use]
    pub fn play_lands_from(&self, zone: terms::Zone) -> terms::Continuous {
        self.objects().play_lands_from(zone)
    }

    #[must_use]
    pub fn no_maximum_hand_size(&self) -> terms::Continuous {
        self.objects().no_maximum_hand_size()
    }

    #[must_use]
    pub fn play_additional_lands(&self, count: u32) -> terms::Continuous {
        self.objects().play_additional_lands(count)
    }

    #[must_use]
    pub fn limit_draws_per_turn(&self, count: u32) -> terms::Continuous {
        self.objects().limit_draws_per_turn(count)
    }

    /// 601.2f, 602.2b. "... costs {1} more ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_more(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {
        self.objects().costs_more(amount)
    }

    /// 601.2f, 118.7, 702.41a. "... costs {1} less ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_less(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {
        self.objects().costs_less(amount)
    }
}

#[cfg(test)]
mod tests {
    use crate::OPPONENT;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::PlayersGroup;

    #[test]
    fn test_usage() {
        let effect = card_text::each(OPPONENT).draw(1);
        assert_eq!(
            effect.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
        assert_eq!(
            effect.affected,
            Some(terms::Subject::Each(logic::Players::Opponents))
        );
        assert_eq!(effect.target, None);
        let each = PlayersGroup(logic::Players::All);
        assert_eq!(
            each.discard(2).kind,
            terms::EffectKind::Discard(terms::Amount::Fixed(2))
        );
        assert_eq!(
            each.gain_life(1).kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        assert_eq!(
            each.lose_life(2).kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(2))
        );
        assert_eq!(
            each.mill(5).kind,
            terms::EffectKind::Mill(terms::Amount::Fixed(5))
        );
        assert_eq!(each.win_the_game().kind, terms::EffectKind::WinTheGame);
        let chained = card_text::draw(1) & card_text::lose_life(1);
        let done = each.do_(chained);
        assert_eq!(
            done.affected,
            Some(terms::Subject::Each(logic::Players::All))
        );
        let cant = card_text::all(OPPONENT).cant_win_the_game();
        assert_eq!(cant.filter, logic::Filter::from(logic::Players::Opponents));
    }
}
