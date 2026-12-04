use crate::card_text;
use crate::logic;
use crate::terms;

/// The players or objects named by “each” in card text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Each {
    Players(logic::Players),
    Objects(logic::Filter),
}

#[rustfmt::skip]
impl From<logic::Players> for Each {
    fn from(players: logic::Players) -> Self { Self::Players(players) }
}

#[rustfmt::skip]
impl From<logic::You> for Each {
    fn from(you: logic::You) -> Self { Self::Players(logic::Players::from(you)) }
}

#[rustfmt::skip]
impl From<logic::Filter> for Each {
    fn from(filter: logic::Filter) -> Self { Self::Objects(filter) }
}

#[rustfmt::skip]
impl Each {
    #[must_use]
    pub fn draw(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::draw(count)) }
    #[must_use]
    pub fn discard(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::discard(count)) }
    #[must_use]
    pub fn gain_life(self, life: u32) -> logic::Effect { self.do_(card_text::gain_life(life)) }
    #[must_use]
    pub fn lose_life(self, life: u32) -> logic::Effect { self.do_(card_text::lose_life(life)) }
    #[must_use]
    pub fn mill(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::mill(count)) }
    #[must_use]
    pub fn win_the_game(self) -> logic::Effect { self.do_(card_text::win_the_game()) }
    #[must_use]
    pub fn get<G: logic::Gets>(self, got: G) -> G::Output { G::build(self.do_(logic::Effect::from_kind(got.kind()))) }
}

impl Each {
    /// CR 702.19b: “Once all those blocking creatures are assigned lethal damage”.
    #[must_use]
    pub fn is_assigned(self, definition: impl Into<logic::DefinitionRef>) -> logic::Condition {
        match self {
            Self::Objects(filter) => {
                logic::Condition::EachAssigned(Box::new(filter), definition.into())
            }
            Self::Players(_) => !logic::Condition::True,
        }
    }

    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        match self {
            Self::Players(_) if effect.affected.is_some() => effect,
            Self::Players(players) => logic::Effect {
                affected: Some(terms::Subject::Each(players)),
                ..effect
            },
            Self::Objects(filter) => logic::Effect {
                kind: terms::EffectKind::Each(filter, Box::new(effect.kind)),
                ..effect
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS;
    use crate::card_text;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use crate::OPPONENT;

    use super::Each;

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
        let each = Each::Players(logic::Players::All);
        assert_eq!(
            each.clone().discard(2).kind,
            terms::EffectKind::Discard(terms::Amount::Fixed(2))
        );
        assert_eq!(
            each.clone().gain_life(1).kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        assert_eq!(
            each.clone().lose_life(2).kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(2))
        );
        assert_eq!(
            each.clone().mill(5).kind,
            terms::EffectKind::Mill(terms::Amount::Fixed(5))
        );
        assert_eq!(
            each.clone().win_the_game().kind,
            terms::EffectKind::WinTheGame
        );
        let chained = card_text::draw(1) & card_text::lose_life(1);
        let done = each.clone().do_(chained);
        assert_eq!(
            done.affected,
            Some(terms::Subject::Each(logic::Players::All))
        );
        let objects =
            Each::Objects(logic::Filter::attacking()).get(pt!(+1, +0)).until_end_of_turn();
        assert_eq!(
            objects.kind,
            terms::EffectKind::Each(
                logic::Filter::attacking(),
                Box::new(terms::EffectKind::ModifyPowerToughness {
                    power: 1,
                    toughness: 0,
                }),
            )
        );
        let definition = ATTACKS.named().unwrap();
        assert_eq!(
            Each::Objects(logic::Filter::attacking()).is_assigned(definition),
            logic::Condition::EachAssigned(Box::new(logic::Filter::attacking()), definition)
        );
        assert_eq!(each.is_assigned(definition), !logic::Condition::True);
    }
}
