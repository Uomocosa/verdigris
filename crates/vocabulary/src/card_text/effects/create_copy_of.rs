use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct CreateCopyEffect(logic::Effect);

impl CreateCopyEffect {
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
    pub const fn tapped(mut self) -> Self {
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
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Created) -> R,
    ) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Created).into())),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<CreateCopyEffect> for logic::Effect {
    fn from(effect: CreateCopyEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn create_copy_of(
    count: impl Into<terms::Amount>,
    source: impl Into<terms::ArgRef>,
) -> CreateCopyEffect {
    CreateCopyEffect::of(count.into(), source.into())
}
