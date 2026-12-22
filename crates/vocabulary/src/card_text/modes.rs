use crate::keywords;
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
pub fn choose_tiered<const N: usize>(modes: [(logic::Cost, logic::Effect); N]) -> logic::Effect {
    let (costs, effects): (Vec<logic::Cost>, Vec<logic::Effect>) = modes.into_iter().unzip();
    logic::Effect::from_kind(terms::EffectKind::Modes(terms::Modes {
        modes: effects,
        count: terms::ModeCount::one(),
        mode_costs: costs
            .into_iter()
            .map(|mana| {
                terms::AdditionalCost::for_chosen_mode(
                    keywords::r702_183a_tiered::ID,
                    mana,
                    Vec::new(),
                )
            })
            .collect(),
    }))
}

#[must_use]
pub fn choose_spree<const N: usize>(modes: [(logic::Cost, logic::Effect); N]) -> logic::Effect {
    let (costs, effects): (Vec<logic::Cost>, Vec<logic::Effect>) = modes.into_iter().unzip();
    logic::Effect::from_kind(terms::EffectKind::Modes(terms::Modes {
        modes: effects,
        count: terms::ModeCount::one_or_more(),
        mode_costs: costs
            .into_iter()
            .map(|mana| {
                terms::AdditionalCost::for_chosen_mode(
                    keywords::r702_172a_spree::ID,
                    mana,
                    Vec::new(),
                )
            })
            .collect(),
    }))
}
