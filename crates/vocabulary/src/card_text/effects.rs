use crate::events;
use crate::logic;
use crate::terms;
use crate::{HARNESSED, MONSTROUS, PLUS_ONE_PLUS_ONE, THIS};
use derive_more::Deref;

#[must_use]
pub fn phase_out(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::PhaseOut, subject.into())
}

#[must_use]
pub fn phase_in(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::PhaseIn, subject.into())
}

#[must_use]
pub fn phase_out_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::PhaseOutAll(filter.into()))
}

#[must_use]
pub fn face_down() -> terms::FaceDownCharacteristics {
    terms::FaceDownCharacteristics::default()
}

#[must_use]
pub fn turn_face_down(
    subject: impl Into<logic::EffectSubject>,
    listed: terms::FaceDownCharacteristics,
) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::TurnFaceDown(listed), subject.into())
}

#[must_use]
pub fn phase_in_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::PhaseInAll(filter.into()))
}

#[must_use]
pub fn destroy(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Destroy, subject.into())
}

#[must_use]
pub fn transform(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Transform, subject.into())
}

#[must_use]
pub fn convert(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Convert, subject.into())
}

#[must_use]
pub fn exile(subject: impl Into<terms::Exiled>) -> logic::Effect {
    logic::Effect::from(subject.into())
}

#[must_use]
pub fn put(object: impl Into<logic::PutObject>) -> logic::PutEffect {
    logic::PutEffect {
        object: object.into(),
        from: None,
        tapped: false,
        enters_face: None,
    }
}

#[must_use]
pub fn counter(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Counter, subject.into())
}

#[must_use]
pub fn draw(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Draw(count.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn mill(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Mill(count.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn pay(cost: impl Into<terms::ScaledCost>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Pay(cost.into()))
}

#[must_use]
pub fn additional_cost(id: terms::KeywordId) -> logic::Additional {
    logic::Additional {
        id,
        mana: logic::Cost::default(),
        parts: Vec::new(),
        from: None,
        repeatable: false,
    }
}

#[must_use]
pub fn lose_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseLife(amount.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn get<G: logic::Gets>(got: G) -> G::Output {
    G::build(logic::Effect::from_kind(got.kind()))
}

#[must_use]
pub fn gain_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::GainLife(amount.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn increase_speed(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::IncreaseSpeed(amount.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn discard(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Discard(count.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn becomes(designation: terms::Designation) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::BecomeDesignation(designation))
}

#[must_use]
pub fn devoured(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Devour(count.into()))
}

#[must_use]
pub fn linked(
    object: impl Into<terms::ArgRef>,
    to: impl Into<terms::ArgRef>,
    designation: terms::Designation,
) -> logic::Effect {
    logic::Effect::for_subject(
        terms::EffectKind::LinkObjects {
            to: to.into(),
            designation,
        },
        logic::EffectSubject::from(object.into()),
    )
}

#[must_use]
pub fn pair(object: impl Into<terms::ArgRef>, partner: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::for_subject(
        terms::EffectKind::Pair {
            partner: partner.into(),
        },
        logic::EffectSubject::from(object.into()),
    )
}

pub fn gain(keyword: logic::Keyword) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(terms::EffectKind::GainKeyword(
        keyword,
    )))
}

pub fn gain_control_of(target: impl Into<logic::Target>) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(terms::EffectKind::GainControl).to(target))
}

pub fn become_color(color: terms::Color) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(terms::EffectKind::BecomeColor(
        vec![color],
    )))
}

#[must_use]
pub const fn additional_phase(phase: logic::Phase) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::AdditionalPhase(phase),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn win_the_game() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::WinTheGame,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn lose_the_game() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseTheGame,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn begin_the_game_on_the_battlefield() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::BeginTheGameOnTheBattlefield,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn regeneration_applied() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::RegenerationApplied,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub const fn put_counters(amount: terms::CounterAmount) -> terms::CounterPut {
    terms::CounterPut { amount }
}

#[must_use]
pub(crate) fn put_counters_effect(amount: terms::CounterAmount) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::PutCounters {
            kind: amount.kind,
            amount: amount.count,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn remove_counters(kind: terms::CounterId, amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::RemoveCounters {
            kind,
            amount: amount.into(),
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn destroy_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::DestroyAll(filter.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn regenerate(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    let mut effect = logic::Effect::for_subject(terms::EffectKind::Regenerate, subject.into());
    effect.duration = terms::Duration::UntilEndOfTurn;
    effect
}

#[must_use]
pub fn remove_all_damage(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::RemoveAllDamage, subject.into())
}

#[must_use]
pub fn double_power(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    let mut effect = logic::Effect::for_subject(terms::EffectKind::DoublePower, subject.into());
    effect.duration = terms::Duration::UntilEndOfTurn;
    effect
}

#[must_use]
pub const fn set_life_total(total: u32) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::SetLifeTotal(total),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn sacrifice(what: impl Into<terms::Sacrificed>) -> logic::Effect {
    logic::Effect::from(what.into())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ChooseEffect(logic::Effect);

impl ChooseEffect {
    #[must_use]
    pub fn for_(self, purpose: terms::ChoiceId) -> Self {
        let Self(mut effect) = self;
        if let terms::EffectKind::Choose { purpose: held, .. } = &mut effect.kind {
            *held = purpose;
        }
        Self(effect)
    }

    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Chosen) -> logic::Effect) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Chosen))),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<ChooseEffect> for logic::Effect {
    fn from(effect: ChooseEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn choose(count: impl Into<terms::Amount>, filter: impl Into<logic::Filter>) -> ChooseEffect {
    ChooseEffect(logic::Effect {
        kind: terms::EffectKind::Choose {
            count: count.into(),
            filter: filter.into(),
            purpose: events::CHOOSE,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    })
}

pub const RESULT_OBJECTS: terms::ArgId = terms::ArgId("608.2/result-objects");

#[must_use]
pub fn attack_with(
    objects: impl Into<terms::ArgRef>,
    player: impl Into<terms::ArgRef>,
) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::BecomeAttacking {
        objects: objects.into(),
        player: player.into(),
    })
}

#[must_use]
pub fn delayed(ability: terms::TriggeredAbility) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CreateDelayedTrigger(Box::new(ability)))
}

#[must_use]
pub const fn take_an_extra_turn() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::ExtraTurn,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[must_use]
pub fn target(count: u32, filter: impl Into<logic::Filter>) -> logic::Target {
    logic::Target {
        min: count,
        count,
        filter: filter.into(),
        when: None,
    }
}

#[must_use]
pub fn target_up_to(count: u32, filter: impl Into<logic::Filter>) -> logic::Target {
    logic::Target {
        min: 0,
        count,
        filter: filter.into(),
        when: None,
    }
}

#[must_use]
pub fn attach(object: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Attach,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: Some(object.into()),
    }
}

#[must_use]
pub fn exchange(object: impl Into<terms::ArgRef>, with: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Exchange(with.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: Some(object.into()),
    }
}

#[must_use]
pub fn detach(object: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Detach,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: Some(object.into()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct CreatesEffect(logic::Effect);

impl CreatesEffect {
    #[must_use]
    pub const fn of(count: terms::Amount, definition: logic::TokenDefinition) -> Self {
        Self(logic::Effect {
            kind: terms::EffectKind::CreateTokens {
                count,
                definition,
                enters_tapped: false,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        })
    }

    #[must_use]
    pub const fn tapped(mut self) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateTokens { enters_tapped, .. } = &mut effect.kind {
            *enters_tapped = true;
        }
        self
    }

    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Created) -> logic::Effect) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Created))),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<CreatesEffect> for logic::Effect {
    fn from(effect: CreatesEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn creates(
    count: impl Into<terms::Amount>,
    token: fn() -> logic::CardDefinition,
) -> CreatesEffect {
    CreatesEffect::of(count.into(), logic::TokenDefinition::from(token))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct CreatesCopyEffect(logic::Effect);

impl CreatesCopyEffect {
    #[must_use]
    pub const fn of(count: terms::Amount, source: terms::ArgRef) -> Self {
        Self(logic::Effect {
            kind: terms::EffectKind::CreateCopyTokens {
                count,
                source,
                colors: None,
                additional_subtypes: Vec::new(),
                power_toughness: None,
                no_mana_cost: false,
                keyword_grants: Vec::new(),
                enters_tapped: false,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        })
    }

    #[must_use]
    pub fn except_color(mut self, color: terms::Color) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateCopyTokens { colors, .. } = &mut effect.kind {
            *colors = Some(vec![color]);
        }
        self
    }

    #[must_use]
    pub const fn enters_tapped(mut self) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateCopyTokens { enters_tapped, .. } = &mut effect.kind {
            *enters_tapped = true;
        }
        self
    }

    #[must_use]
    pub const fn no_mana_cost(mut self) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateCopyTokens { no_mana_cost, .. } = &mut effect.kind {
            *no_mana_cost = true;
        }
        self
    }

    #[must_use]
    pub fn in_addition_to_types(mut self, subtype: terms::SubtypeId) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateCopyTokens {
            additional_subtypes,
            ..
        } = &mut effect.kind
        {
            additional_subtypes.push(subtype);
        }
        self
    }

    #[must_use]
    pub const fn except_power_toughness(mut self, power_toughness: terms::PowerToughness) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateCopyTokens {
            power_toughness: copied,
            ..
        } = &mut effect.kind
        {
            *copied = Some(power_toughness);
        }
        self
    }

    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Created) -> logic::Effect) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Created))),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<CreatesCopyEffect> for logic::Effect {
    fn from(effect: CreatesCopyEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn exile_objects(reference: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::ExileObjects(reference.into()))
}

#[must_use]
pub fn creates_copy_of(
    count: impl Into<terms::Amount>,
    source: impl Into<terms::ArgRef>,
) -> CreatesCopyEffect {
    CreatesCopyEffect::of(count.into(), source.into())
}

#[must_use]
pub fn spell_ability(effect: impl Into<logic::Effect>) -> terms::Modification {
    terms::Modification::from(effect.into())
}

#[must_use]
pub fn spell_ability_before(effect: impl Into<logic::Effect>) -> terms::Modification {
    terms::Modification::SpellBefore(Box::new(effect.into()))
}

#[must_use]
pub fn copy(object: impl Into<terms::ArgRef>) -> CopyOf {
    CopyOf {
        object: object.into(),
        except: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CopyOf {
    object: terms::ArgRef,
    except: Option<terms::KeywordId>,
}

impl CopyOf {
    #[must_use]
    pub const fn except(mut self, keyword: &logic::Keyword) -> Self {
        self.except = Some(keyword.id);
        self
    }

    const fn with_count(self, count: terms::Amount) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::CopySpell {
                count,
                for_player: terms::SpellCopyPlayer::Controller,
                except: self.except,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: Some(self.object),
        }
    }
}

impl From<CopyOf> for logic::Effect {
    fn from(copy: CopyOf) -> Self {
        copy.with_count(terms::Amount::Fixed(1))
    }
}

impl std::ops::Mul<terms::Amount> for CopyOf {
    type Output = logic::Effect;

    fn mul(self, count: terms::Amount) -> logic::Effect {
        self.with_count(count)
    }
}

impl std::ops::BitAnd<logic::Effect> for CopyOf {
    type Output = logic::Effect;

    fn bitand(self, next: logic::Effect) -> Self::Output {
        self.with_count(terms::Amount::Fixed(1)) & next
    }
}

#[must_use]
pub const fn open_attraction() -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::OpenAttraction)
}

#[must_use]
pub const fn exile_from_top_of(zone: terms::OwnedZoneName) -> ExileFromTopZone {
    ExileFromTopZone { zone }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExileFromTopZone {
    zone: terms::OwnedZoneName,
}

impl ExileFromTopZone {
    #[must_use]
    pub const fn until(self, until: logic::Filter) -> ExileFromTopEffect {
        ExileFromTopEffect {
            zone: self.zone,
            until,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExileFromTopEffect {
    zone: terms::OwnedZoneName,
    until: logic::Filter,
}

impl ExileFromTopEffect {
    #[must_use]
    pub fn then(
        self,
        follow_up: impl FnOnce(logic::ExiledFromTop) -> logic::Effect,
    ) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::ExileFromTop {
                zone: self.zone,
                until: self.until,
                then: Some(Box::new(follow_up(logic::ExiledFromTop))),
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        }
    }
}

#[must_use]
pub fn copy_card(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::CopyCard, subject.into())
}

#[must_use]
pub fn cast_without_paying(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::CastWithoutPaying, subject.into())
}

#[must_use]
pub const fn cast_for(alternative: terms::AlternativeCost) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CastForAlternativeCost(alternative))
}

#[must_use]
pub fn cast_without_paying_objects(reference: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CastObjects(reference.into()))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct RevealTopEffect(logic::Effect);

impl RevealTopEffect {
    #[must_use]
    pub fn matching(self, filter: impl Into<logic::Filter>) -> Self {
        let Self(mut effect) = self;
        if let terms::EffectKind::RevealTop { filter: held, .. } = &mut effect.kind {
            *held = Some(filter.into());
        }
        Self(effect)
    }

    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Revealed) -> logic::Effect) -> logic::Effect {
        let Self(mut effect) = self;
        if let terms::EffectKind::RevealTop { then, .. } = &mut effect.kind {
            *then = Some(Box::new(follow_up(logic::Revealed)));
        }
        effect
    }
}

#[rustfmt::skip]
impl From<RevealTopEffect> for logic::Effect {
    fn from(effect: RevealTopEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub const fn reveal_top(count: u32, zone: terms::OwnedZoneName) -> RevealTopEffect {
    RevealTopEffect(logic::Effect {
        kind: terms::EffectKind::RevealTop {
            count,
            zone,
            filter: None,
            then: None,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct LookAtTopEffect(logic::Effect);

impl LookAtTopEffect {
    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Looked) -> logic::Effect) -> logic::Effect {
        let Self(mut effect) = self;
        if let terms::EffectKind::LookAtTop { then, .. } = &mut effect.kind {
            *then = Some(Box::new(follow_up(logic::Looked)));
        }
        effect
    }
}

#[rustfmt::skip]
impl From<LookAtTopEffect> for logic::Effect {
    fn from(effect: LookAtTopEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub const fn look_at_top(count: u32, zone: terms::OwnedZoneName) -> LookAtTopEffect {
    LookAtTopEffect(logic::Effect {
        kind: terms::EffectKind::LookAtTop {
            count,
            zone,
            then: None,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    })
}

#[must_use]
pub const fn copy_spell_for_chosen_opponent() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::CopySpell {
            count: terms::Amount::Fixed(1),
            for_player: terms::SpellCopyPlayer::ChosenOpponent,
            except: None,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Conditional {
    when: logic::Condition,
    then: logic::Effect,
}

impl logic::Effect {
    #[must_use]
    pub const fn if_(self, when: logic::Condition) -> Conditional {
        Conditional { when, then: self }
    }
}

impl Conditional {
    #[must_use]
    pub fn otherwise(self, otherwise: impl Into<logic::Effect>) -> logic::Effect {
        let Self { when, then } = self;
        let otherwise = otherwise.into();
        logic::Effect {
            kind: terms::EffectKind::Conditional {
                when,
                then: Box::new(then.kind.clone()),
                otherwise: Box::new(otherwise.kind),
            },
            ..then
        }
    }
}

#[must_use]
pub fn harness(object: impl Into<terms::ArgRef>) -> logic::Effect {
    let arg: terms::ArgRef = object.into();
    logic::Effect::from_kind(terms::EffectKind::Conditional {
        when: !logic::Condition::HasDesignation(HARNESSED).of(arg),
        then: Box::new(terms::EffectKind::BecomeDesignation(HARNESSED)),
        otherwise: Box::new(terms::EffectKind::Nothing),
    })
    .object_from(arg)
}

#[must_use]
pub fn monstrosity(n: i32) -> logic::Effect {
    let is_monstrous = THIS.is(MONSTROUS);
    let counters = logic::Effect::from_kind(terms::EffectKind::Conditional {
        when: !is_monstrous.clone(),
        then: Box::new(logic::Gets::kind(
            terms::KeywordAmount(n) * PLUS_ONE_PLUS_ONE,
        )),
        otherwise: Box::new(terms::EffectKind::Nothing),
    })
    .object_from(THIS);
    counters
        & logic::Effect::from_kind(terms::EffectKind::Conditional {
            when: !is_monstrous,
            then: Box::new(terms::EffectKind::BecomeDesignation(MONSTROUS)),
            otherwise: Box::new(terms::EffectKind::Nothing),
        })
        .object_from(THIS)
}

#[must_use]
pub const fn search(zone: terms::Zone) -> SearchZone {
    SearchZone {
        zone,
        affected: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchZone {
    pub(crate) zone: terms::Zone,
    pub(crate) affected: Option<terms::Subject>,
}

impl SearchZone {
    #[must_use]
    pub(crate) fn by(self, subject: impl Into<terms::Subject>) -> Self {
        Self {
            affected: Some(subject.into()),
            ..self
        }
    }

    #[must_use]
    pub fn for_(self, selection: terms::Selection) -> SearchEffect {
        SearchEffect {
            count: selection.count,
            zone: self.zone,
            filter: selection.filter,
            affected: self.affected,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchEffect {
    pub count: terms::Amount,
    pub zone: terms::Zone,
    pub filter: logic::Filter,
    pub(crate) affected: Option<terms::Subject>,
}

impl SearchEffect {
    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Found) -> logic::Effect) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::Search {
                count: self.count,
                zone: self.zone,
                filter: self.filter,
                then: Some(Box::new(follow_up(logic::Found))),
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: self.affected,
            may: None,
            object: None,
        }
    }
}

#[must_use]
pub const fn shuffle(zone: terms::Zone) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Shuffle { zone },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
