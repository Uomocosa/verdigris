use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// Every object matching a filter: what `all(..)` and `each(..)` name when handed
/// a filter. The two words are synonyms; a card uses the printed one.
///
/// An ongoing change on a permanent (`get`, `gain`, `becomes`, …) is a static
/// ability while it is on the battlefield (611.3b); with a time word after it
/// (`until_end_of_turn()`, `for_the_rest_of_the_game()`) it is an effect of a
/// resolving spell or ability (611.2a), and the set of objects is fixed when
/// that effect begins (611.2c). Without a time word it cannot stand where an
/// effect goes:
///
/// ```
/// use vocabulary::{card_text, creature, pt};
///
/// let _static = card_text::all(creature()).get(pt!(+1, +1));
/// let _lasting = card_text::all(creature()).get(pt!(+1, +1)).until_end_of_turn();
/// ```
///
/// ```compile_fail
/// use vocabulary::{card_text, creature, pt, ATTACK, THIS};
///
/// let _ = card_text::whenever(THIS.provided(ATTACK), |_| {
///     card_text::all(creature()).get(pt!(+1, +1))
/// });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ObjectsGroup(pub logic::Filter);

#[rustfmt::skip]
impl ObjectsGroup {
    #[must_use]
    pub fn is_assigned(self, definition: impl Into<logic::DefinitionRef>) -> logic::Condition { logic::Condition::EachAssigned(Box::new((*self).clone()), definition.into()) }
}

impl ObjectsGroup {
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
impl ObjectsGroup {
    #[must_use]
    pub fn do_(&self, effect: logic::Effect) -> logic::Effect {}

    fn controlled_by_target(
        target: logic::Target,
        base: u32,
        targets: &mut Vec<logic::Target>,
    ) -> logic::Condition {
    }

    #[must_use]
    pub fn gain(&self, ability: impl Into<logic::Ability>) -> terms::Continuous {}

    #[must_use]
    pub fn get(&self, pt: terms::PowerToughness) -> terms::Continuous {}

    /// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
    /// an object’s card type, subtype, and/or supertype.
    ///
    /// "... becomes ..." / "in addition to its other types": the objects gain the given
    /// type line. What is retained of their prior types is 205.1b's case, read off the line:
    /// a creature type named replaces existing creature types, none named keeps them all.
    #[must_use]
    pub fn becomes(&self, line: impl Into<logic::TypeLine>) -> terms::Continuous {}

    /// 613.4b Layer 7b: Effects that set power and/or toughness to a specific number or
    /// value are applied. Effects that refer to the base power and/or toughness of a
    /// creature apply in this layer.
    ///
    /// "... becomes a 0/0 ...": set base power and toughness.
    #[must_use]
    pub fn base_pt(&self, pt: terms::PowerToughness) -> terms::Continuous {}

    #[must_use]
    pub fn lose(&self, keyword: logic::Keyword) -> terms::Continuous {}

    #[must_use]
    pub fn attack_as_though_it_had_haste(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cast_spells_as_though_they_had_flash(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_attack(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_block(&self) -> terms::Continuous {}

    #[must_use]
    pub fn attack_without_tapping(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant_lose_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant<E: logic::event::Event>(
        &self,
        subject: impl logic::CantSubject<E>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn cant_win_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn dont_lose_unspent_mana(&self) -> terms::Continuous {}

    #[must_use]
    pub fn tap_when_attacking(&self) -> terms::Continuous {}

    #[must_use]
    pub fn as_though(
        &self,
        restriction: logic::RestrictionId,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: logic::RestrictionId,
        alternative: logic::Condition,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn restriction<E: logic::event::Event>(
        &self,
        holder: impl Into<terms::ArgRef>,
        requirement: logic::Condition,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn requirement<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn skip<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn perform<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn enter_tapped(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_lands_from(&self, zone: terms::Zone) -> terms::Continuous {}

    #[must_use]
    pub fn no_maximum_hand_size(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_additional_lands(&self, count: u32) -> terms::Continuous {}

    #[must_use]
    pub fn can_block_an_additional_creature(&self) -> terms::Continuous {}

    #[must_use]
    pub fn limit_draws_per_turn(&self, count: u32) -> terms::Continuous {}

    /// 601.2f, 602.2b. "... costs {1} more ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_more(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {}

    /// 601.2f, 118.7, 702.41a. "... costs {1} less ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_less(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {}
}

#[rustfmt::skip]
impl ObjectsGroup {
    /// "... are considered to [definition]": the definition also holds for every object the
    /// filter matches, on the definition's own events (`ATTACK_ALONE` -> `Attack`).
    #[must_use]
    pub fn counts_as(&self, definition: impl Into<logic::Definition>) -> terms::Continuous { terms::Continuous::new(self, definition.into().widened(logic::Condition::True)) }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::PLAYER;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::ObjectsGroup;

    #[test]
    fn test_usage() {
        let lasting = card_text::each(card_text::attacking()).get(pt!(+1, +0)).until_end_of_turn();
        assert_eq!(
            lasting.kind,
            terms::EffectKind::Each(
                logic::Filter::attacking(),
                Box::new(terms::EffectKind::ModifyPowerToughness {
                    power: terms::Amount::SignedFixed(1),
                    toughness: terms::Amount::SignedFixed(0),
                }),
            )
        );
        assert_eq!(lasting.duration, terms::Duration::UntilEndOfTurn);
        let definition = ATTACK.named().unwrap();
        assert_eq!(
            ObjectsGroup(logic::Filter::attacking()).is_assigned(definition.clone()),
            logic::Condition::EachAssigned(Box::new(logic::Filter::attacking()), definition)
        );
        let tapped = card_text::tap(card_text::each(
            card_text::land() & card_text::controlled_by(card_text::target(1, PLAYER)),
        ));
        let tapped_effect: logic::Effect = tapped.into();
        assert_eq!(tapped_effect.target, Some(card_text::target(1, PLAYER)));
        assert!(matches!(tapped_effect.kind, terms::EffectKind::Each(_, _)));
        let exiled = card_text::exile(ObjectsGroup(logic::Filter::attacking()));
        let exiled_effect: logic::Effect = exiled.into();
        assert!(matches!(
            exiled_effect.kind,
            terms::EffectKind::Each(_, inner)
                if matches!(*inner, terms::EffectKind::Exile)
        ));
        let destroyed_all = card_text::destroy(card_text::all(creature()));
        let destroyed_each = card_text::destroy(card_text::each(creature()));
        assert_eq!(destroyed_all, destroyed_each);
    }
}
