use crate::THIS;
use crate::card_text;
use crate::creature;
use crate::events;
use crate::logic;
use crate::terms;

/// The objects an effect applies to and how many to choose.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Target {
    /// The fewest targets that must be chosen: `count` for “target”, 0 for “up to”.
    pub min: u32,
    /// The most targets that may be chosen.
    pub count: u32,
    pub filter: logic::Filter,
    /// 601.2c: this target is required only while the condition holds (a cost choice
    /// made at 601.2b), otherwise the spell is cast as though it did not require it.
    pub when: Option<logic::Condition>,
}

impl Target {
    /// Stamps a paid-cost instance onto this target's filter and its `when` condition.
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        self.filter.stamp_paid_instance(id, instance);
        if let Some(when) = &mut self.when {
            when.stamp_paid_instance(id, instance);
        }
    }
}

impl From<terms::This> for Target {
    fn from(_: terms::This) -> Self {
        Self {
            min: 1,
            count: 1,
            filter: creature() & logic::Filter::from(THIS),
            when: None,
        }
    }
}

#[rustfmt::skip]
impl From<terms::ArgRef> for Target {
    fn from(reference: terms::ArgRef) -> Self {
        Self {
            min: 1,
            count: 1,
            filter: logic::Condition::Is(reference).into(),
            when: None,
        }
    }
}

#[rustfmt::skip]
impl Target {
    #[must_use]
    pub fn draw(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::draw(count)) }
    #[must_use]
    pub fn discard(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::discard(terms::Discarded::Count(count.into())).into()) }
    #[must_use]
    pub fn sacrifice(self, what: impl card_text::SacrificeArg<Output = logic::CostOrEffect>) -> logic::Effect {
        self.do_(card_text::sacrifice(what).into())
    }
    #[must_use]
    pub fn gain_life(self, life: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::gain_life(life)) }
    #[must_use]
    pub fn lose_life(self, life: impl Into<terms::Amount>) -> card_text::LoseLifeEffect { self.do_(card_text::lose_life(life)).into() }
    #[must_use]
    pub fn mill(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::mill(count)) }
    #[must_use]
    pub fn win_the_game(self) -> logic::Effect { self.do_(card_text::win_the_game()) }
    #[must_use]
    pub fn take_an_extra_turn(self) -> logic::Effect { self.do_(card_text::take_an_extra_turn()) }
    #[must_use]
    pub fn get<G: logic::Gets>(self, got: G) -> G::Output { G::build(self.do_(logic::Effect::from_kind(got.kind()))) }
    pub fn gain(self, gained: impl logic::Gains) -> logic::Lasting { logic::Lasting::from(self.do_(logic::Effect::from_kind(gained.gain_kind()))) }
    #[must_use]
    pub fn untap(self) -> logic::Effect { self.do_(logic::Effect::from_kind(terms::EffectKind::Untap)) }
    #[must_use]
    pub fn tap(self) -> logic::Effect { self.do_(logic::Effect::from_kind(terms::EffectKind::Tap)) }
    pub fn become_color(self, color: terms::Color) -> logic::Lasting { card_text::become_color(color).to(self) }
    /// "That permanent becomes ...": a type line changes the target's types until a
    /// duration is stated (205.1b).
    #[must_use]
    pub fn becomes<B: logic::Becomes<Self>>(self, what: B) -> B::Output { what.becomes(self) }
}

impl Target {
    /// This creature must block if able (509.1c, the `Must` requirement on `DeclareBlocker`).
    pub fn must_block(self) -> logic::Lasting {
        let modification = terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::DeclareBlocker>(),
            change: terms::Change::Must,
        });
        let kind = terms::EffectKind::ApplyModification(modification);
        logic::Lasting::from(self.do_(logic::Effect::from_kind(kind)))
    }

    /// This creature must block the named attacker this combat if able
    /// (702.39a, 509.1c; a `MustBlock` requirement naming that attacker).
    pub fn must_block_this(self, attacker: impl Into<terms::ArgRef>) -> logic::Lasting {
        let modification = terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::DeclareBlocker>(),
            change: terms::Change::MustBlock {
                attacker: attacker.into(),
            },
        });
        let kind = terms::EffectKind::ApplyModification(modification);
        logic::Lasting::from(self.do_(logic::Effect::from_kind(kind)))
    }

    /// 601.2c The player announces their choice of an appropriate object or player for
    /// each target the spell requires. A spell may require some targets only if an
    /// alternative or additional cost (such as a kicker cost) or a particular mode was
    /// chosen for it; otherwise, the spell is cast as though it did not require those
    /// targets.
    ///
    /// This target exists only while `condition` holds at 601.2c, when the 601.2b cost
    /// announcement is already known (702.113b awaken, 702.33g kicker).
    #[must_use]
    pub fn only_if(mut self, condition: logic::Condition) -> Self {
        self.when = Some(condition);
        self
    }

    /// "... becomes a 0/0 ...": set the target's base power and toughness (613.4b).
    pub fn base_pt(self, pt: terms::PowerToughness) -> logic::Lasting {
        let modification = terms::Modification::Characteristic(terms::Layered::SetPowerToughness {
            power: pt.power,
            toughness: pt.toughness,
        });
        self.apply(modification)
    }

    /// 611.2a: apply the stated modification to the target for the effect's duration
    /// (the generic lasting transport; `must_block` above is its rule-change case).
    pub fn apply(self, modification: terms::Modification) -> logic::Lasting {
        let kind = terms::EffectKind::ApplyModification(modification);
        logic::Lasting::from(self.do_(logic::Effect::from_kind(kind)))
    }

    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        if effect.target.is_some() {
            effect
        } else {
            logic::Effect {
                target: Some(self),
                ..effect
            }
        }
    }

    /// 608.2d: “target player may [effect]” — the chosen target player decides, and the
    /// closure writes the effect with that player as a reference (`LIBRARY.of(player)`), so
    /// the search, its hand and its shuffle are theirs. The reference names this target
    /// among the resolving ability's chosen targets; like `YOU.may`, declining produces
    /// nothing and the surrounding instructions go on.
    #[must_use]
    pub fn may<F: FnOnce(terms::ArgRef) -> logic::Effect>(self, effect: F) -> logic::Effect {
        let mut effect = self.do_(effect(terms::ArgRef::ChosenTargetPlayer(0)));
        effect.may = Some(terms::Subject::One(terms::ArgRef::ChosenTargetPlayer(0)));
        effect
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::LIBRARY;
    use crate::POISON;
    use crate::creature;

    use super::Target;

    #[test]
    fn test_usage() {
        let target = card_text::target(1, PLAYER);
        let effect = target.clone().discard(2);
        assert_eq!(
            effect.kind,
            terms::EffectKind::Discard(terms::Amount::Fixed(2))
        );
        assert_eq!(effect.target, Some(target));
        let sacrificed = card_text::target(1, PLAYER).sacrifice(card_text::one(creature()));
        assert_eq!(
            sacrificed.kind,
            terms::EffectKind::Sacrifice {
                count: terms::Amount::Fixed(1),
                filter: creature(),
            }
        );
        assert_eq!(sacrificed.target, Some(card_text::target(1, PLAYER)));
        assert_eq!(effect.affected, None);
        let drawn = card_text::target(1, PLAYER).draw(3);
        assert_eq!(drawn.kind, terms::EffectKind::Draw(terms::Amount::Fixed(3)));
        assert_eq!(drawn.target, Some(card_text::target(1, PLAYER)));
        let gained = card_text::target(1, PLAYER).gain_life(1);
        assert_eq!(
            gained.kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        let lost = card_text::target(1, PLAYER).lose_life(3);
        assert_eq!(
            lost.kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(3))
        );
        let milled = card_text::target(1, PLAYER).mill(5);
        assert_eq!(
            milled.kind,
            terms::EffectKind::Mill(terms::Amount::Fixed(5))
        );
        let won = card_text::target(1, PLAYER).win_the_game();
        assert_eq!(won.kind, terms::EffectKind::WinTheGame);
        let extra = card_text::target(1, PLAYER).take_an_extra_turn();
        assert_eq!(extra.kind, terms::EffectKind::ExtraTurn);
        assert_eq!(extra.target, Some(card_text::target(1, PLAYER)));
        let pumped = card_text::target(1, creature())
            .get(terms::PowerToughness {
                power: 3,
                toughness: 3,
            })
            .until_end_of_turn();
        assert_eq!(
            pumped.kind,
            terms::EffectKind::ModifyPowerToughness {
                power: terms::Amount::SignedFixed(3),
                toughness: terms::Amount::SignedFixed(3)
            }
        );
        let grown = card_text::put_counters(3 * POISON).to(card_text::target(1, creature()));
        assert_eq!(
            grown.kind,
            terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(3),
            }
        );
        let drawn = logic::Ability::from(card_text::draw(1));
        let gained_list = card_text::target(1, creature())
            .gain(terms::Abilities(vec![drawn.clone()]))
            .until_end_of_turn();
        let list_kind = terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
            terms::Layered::GainAbilities(vec![drawn]),
        ));
        assert_eq!(gained_list.kind, list_kind);
        let granted = card_text::target(1, creature())
            .gain(logic::Keyword::from_plain(
                terms::KeywordId("test/hexproof"),
                vec![],
            ))
            .until_end_of_turn();
        assert_eq!(granted.target, Some(card_text::target(1, creature())));
        let recoloured =
            card_text::target(1, creature()).become_color(terms::Color::Blue).until_end_of_turn();
        assert_eq!(
            recoloured.kind,
            terms::EffectKind::BecomeColor(vec![terms::Color::Blue])
        );
        assert_eq!(recoloured.target, Some(card_text::target(1, creature())));
        let chained = card_text::draw(3) & card_text::lose_life(3);
        let done = card_text::target(1, PLAYER).do_(chained);
        assert_eq!(done.target, Some(card_text::target(1, PLAYER)));
        assert_eq!(
            done.follow_ups[0],
            Some(terms::EffectKind::LoseLife(terms::Amount::Fixed(3)))
        );
        let created = Target::from(terms::ArgRef::Created);
        assert_eq!(created.count, 1);
        assert_eq!(
            created.filter,
            logic::Filter::from(logic::Condition::Is(terms::ArgRef::Created))
        );
        let up_to = card_text::target_up_to(2, creature());
        assert_eq!(up_to.min, 0);
        assert_eq!(up_to.count, 2);
    }

    #[test]
    fn may_names_the_chosen_target_player() {
        let player = terms::ArgRef::ChosenTargetPlayer(0);
        let optional =
            card_text::target(1, PLAYER).may(|player| card_text::shuffle(LIBRARY.of(player)));
        assert_eq!(optional.may, Some(terms::Subject::One(player)));
        assert_eq!(optional.target, Some(card_text::target(1, PLAYER)));
        assert_eq!(
            optional.kind,
            terms::EffectKind::Shuffle {
                zone: LIBRARY.of(player).into()
            }
        );
    }

    #[test]
    fn gain_takes_any_ability() {
        let gained_ability = card_text::target(1, creature())
            .gain(logic::Ability::from(card_text::draw(1)))
            .until_end_of_turn();
        assert_eq!(
            gained_ability.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::GainAbilities(vec![logic::Ability::from(card_text::draw(1))])
            )),
            "613.1f: a target gains any ability, not only a keyword"
        );
        assert_eq!(
            gained_ability.target,
            Some(card_text::target(1, creature()))
        );
    }

    #[test]
    fn untap_targets_the_subject() {
        let untapped = card_text::target(1, creature()).untap();
        assert_eq!(untapped.kind, terms::EffectKind::Untap);
        assert_eq!(untapped.target, Some(card_text::target(1, creature())));
    }

    #[test]
    fn gain_control_of_targets_the_subject_with_a_duration() {
        let gained =
            card_text::gain_control_of(card_text::target(1, creature())).until_end_of_turn();
        assert_eq!(gained.kind, terms::EffectKind::GainControl);
        assert_eq!(gained.target, Some(card_text::target(1, creature())));
        assert_eq!(gained.duration, terms::Duration::UntilEndOfTurn);
    }
}
