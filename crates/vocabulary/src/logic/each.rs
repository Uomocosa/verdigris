use atomic_delegate_macros::atomic_delegates;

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
    pub fn discard(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::discard(terms::Discarded::Count(count.into())).into()) }
    #[must_use]
    pub fn gain_life(self, life: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::gain_life(life)) }
    #[must_use]
    pub fn lose_life(self, life: impl Into<terms::Amount>) -> card_text::LoseLifeEffect { self.do_(card_text::lose_life(life)).into() }
    #[must_use]
    pub fn mill(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::mill(count)) }
    #[must_use]
    pub fn sacrifice(self, what: impl card_text::SacrificeArg<Output = logic::CostOrEffect>) -> logic::Effect { self.do_(card_text::sacrifice(what).into()) }
    #[must_use]
    pub fn tap(self) -> logic::Effect { self.do_(logic::Effect::from_kind(terms::EffectKind::Tap)) }
    /// “Exile each [object]”: exiles every object the filter names (701.13a).
    #[must_use]
    pub fn exile(self) -> logic::Effect { self.do_(logic::Effect::from_kind(terms::EffectKind::Exile)) }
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
            Self::Objects(filter) => Self::objects_each(&filter, effect),
        }
    }

    pub(crate) fn hoist_target(
        condition: logic::Condition,
        base: u32,
        targets: &mut Vec<logic::Target>,
    ) -> logic::Condition {
        match condition {
            logic::Condition::ControlledByTarget(target) => {
                Self::controlled_by_target(*target, base, targets)
            }
            logic::Condition::All(conditions) => logic::Condition::All(
                conditions
                    .into_iter()
                    .map(|condition| Self::hoist_target(condition, base, targets))
                    .collect(),
            ),
            logic::Condition::Any(conditions) => logic::Condition::Any(
                conditions
                    .into_iter()
                    .map(|condition| Self::hoist_target(condition, base, targets))
                    .collect(),
            ),
            logic::Condition::Not(inner) => !Self::hoist_target(*inner, base, targets),
            logic::Condition::Of(role, inner) => {
                logic::Condition::Of(role, Box::new(Self::hoist_target(*inner, base, targets)))
            }
            logic::Condition::CountOf(inner, comparison) => logic::Condition::CountOf(
                Box::new(Self::hoist_target(*inner, base, targets)),
                comparison,
            ),
            logic::Condition::Bracketed(inner) => {
                logic::Condition::Bracketed(Box::new(Self::hoist_target(*inner, base, targets)))
            }
            other => other,
        }
    }
}

#[atomic_delegates]
impl Each {
    fn objects_each(filter: &logic::Filter, effect: logic::Effect) -> logic::Effect {}

    fn controlled_by_target(
        target: logic::Target,
        base: u32,
        targets: &mut Vec<logic::Target>,
    ) -> logic::Condition {
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::PLAYER;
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
                    power: terms::Amount::SignedFixed(1),
                    toughness: terms::Amount::SignedFixed(0),
                }),
            )
        );
        let definition = ATTACK.named().unwrap();
        assert_eq!(
            Each::Objects(logic::Filter::attacking()).is_assigned(definition),
            logic::Condition::EachAssigned(Box::new(logic::Filter::attacking()), definition)
        );
        assert_eq!(each.is_assigned(definition), !logic::Condition::True);
        let tapped = card_text::each(
            card_text::land() & card_text::controlled_by(card_text::target(1, PLAYER)),
        )
        .tap();
        assert_eq!(tapped.target, Some(card_text::target(1, PLAYER)));
        assert!(matches!(tapped.kind, terms::EffectKind::Each(_, _)));
        let exiled = Each::Objects(logic::Filter::attacking()).exile();
        assert!(matches!(
            exiled.kind,
            terms::EffectKind::Each(_, inner)
                if matches!(*inner, terms::EffectKind::Exile)
        ));
    }
}
