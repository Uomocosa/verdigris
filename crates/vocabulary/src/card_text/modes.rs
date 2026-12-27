use crate::logic;
use crate::terms;

#[must_use]
pub fn choose_one<const N: usize>(modes: [logic::Effect; N]) -> logic::Effect {
    choose_modes(modes, terms::ModeCount::one())
}

#[must_use]
pub fn choose_one_or_both<const N: usize>(modes: [logic::Effect; N]) -> logic::Effect {
    choose_modes(modes, terms::ModeCount::one_or_both())
}

#[must_use]
pub fn choose_two<const N: usize>(modes: [logic::Effect; N]) -> logic::Effect {
    choose_modes(modes, terms::ModeCount::exactly(2))
}

#[must_use]
pub fn choose_one_or_more<const N: usize>(modes: [logic::Effect; N]) -> logic::Effect {
    choose_modes(modes, terms::ModeCount::one_or_more())
}

#[must_use]
pub fn choose_up_to<const N: usize>(modes: [logic::Effect; N], count: u32) -> logic::Effect {
    choose_modes(modes, terms::ModeCount::up_to(count))
}

#[must_use]
pub fn choose_modes<const N: usize>(
    modes: [logic::Effect; N],
    count: terms::ModeCount,
) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Modes(terms::Modes {
        modes: modes.into(),
        count,
        mode_costs: Vec::new(),
    }))
}

#[must_use]
pub const fn choose_mode_count(count: terms::ModeCount) -> terms::Modification {
    terms::Modification::ModeCount(count)
}

#[must_use]
pub fn costs_of_chosen_modes() -> logic::CostExpr {
    logic::CostExpr::default()
}

#[must_use]
pub fn choose_tiered<const N: usize>(modes: [(logic::Cost, logic::Effect); N]) -> logic::Effect {
    let (costs, effects): (Vec<logic::Cost>, Vec<logic::Effect>) = modes.into_iter().unzip();
    logic::Effect::from_kind(terms::EffectKind::Modes(terms::Modes {
        modes: effects,
        count: terms::ModeCount::exactly(0),
        mode_costs: costs
            .into_iter()
            .map(|mana| {
                terms::AdditionalCost::for_chosen_mode(terms::KeywordId(""), mana, Vec::new())
            })
            .collect(),
    }))
}

#[must_use]
pub fn choose_spree<const N: usize>(modes: [(logic::Cost, logic::Effect); N]) -> logic::Effect {
    let (costs, effects): (Vec<logic::Cost>, Vec<logic::Effect>) = modes.into_iter().unzip();
    logic::Effect::from_kind(terms::EffectKind::Modes(terms::Modes {
        modes: effects,
        count: terms::ModeCount::exactly(0),
        mode_costs: costs
            .into_iter()
            .map(|mana| {
                terms::AdditionalCost::for_chosen_mode(terms::KeywordId(""), mana, Vec::new())
            })
            .collect(),
    }))
}
