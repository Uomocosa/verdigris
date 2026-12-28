use crate::card_text;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CopyOfToken {
    source: terms::ArgRef,
    colors: Option<Vec<terms::Color>>,
    additional_subtypes: Vec<terms::SubtypeId>,
    power_toughness: Option<terms::PowerToughness>,
    no_mana_cost: bool,
}

impl CopyOfToken {
    #[must_use]
    pub fn except_color(mut self, color: terms::Color) -> Self {
        self.colors = Some(vec![color]);
        self
    }

    #[must_use]
    pub const fn no_mana_cost(mut self) -> Self {
        self.no_mana_cost = true;
        self
    }

    #[must_use]
    pub fn in_addition_to_types(mut self, subtype: terms::SubtypeId) -> Self {
        self.additional_subtypes.push(subtype);
        self
    }

    #[must_use]
    pub const fn except_power_toughness(mut self, power_toughness: terms::PowerToughness) -> Self {
        self.power_toughness = Some(power_toughness);
        self
    }
}

impl card_text::TokenToCreate for CopyOfToken {
    fn kind(self, count: terms::Amount) -> terms::EffectKind {
        terms::EffectKind::CreateCopyTokens {
            count,
            source: self.source,
            colors: self.colors,
            additional_subtypes: self.additional_subtypes,
            power_toughness: self.power_toughness,
            no_mana_cost: self.no_mana_cost,
            keyword_grants: Vec::new(),
            enters_tapped: false,
            attacking: None,
        }
    }
}

#[must_use]
pub fn copy_of(source: impl Into<terms::ArgRef>) -> CopyOfToken {
    CopyOfToken {
        source: source.into(),
        colors: None,
        additional_subtypes: Vec::new(),
        power_toughness: None,
        no_mana_cost: false,
    }
}
