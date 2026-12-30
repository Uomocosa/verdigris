use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 602.1.
///
/// Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]”
///
/// # See also
///
/// 113.3b Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]” A player may activate such an ability whenever they have
/// priority. Doing so puts it on the stack, where it remains until it’s countered, it resolves, or
/// it otherwise leaves the stack. See rule 602, “Activating Activated Abilities.”
///
/// 113.6b An ability that states which zones it functions in functions only from those zones.
///
/// 605.1a An activated ability is a mana ability if it meets all of the following criteria: it
/// doesn’t require a target (see rule 115.6), it could add mana to a player’s mana pool when it
/// resolves, and it’s not a loyalty ability. (See rule 606, “Loyalty Abilities.”)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ActivatedAbility {
    /// A mana-producing ability: no target, no stack.
    Mana {
        cost: logic::Cost,
        produces: logic::ManaType,
        zone: terms::ZoneName,
        timing: terms::Timing,
    },
    /// An ability with an effect that uses the stack.
    Effect {
        cost: logic::Cost,
        effect: Box<logic::Effect>,
        zone: terms::ZoneName,
        timing: terms::Timing,
        instructions: terms::ActivationInstructions,
        /// The keyword that wrote this ability, stamped by `stamp_paid_instance` when the
        /// keyword's abilities are expanded (`Keyword::abilities_with_instance`); `None` for an
        /// ability no keyword wrote. The resolving ability's keyword is written as the `cause`
        /// of the events it makes (608.2), which `by_ability(..)` reads.
        keyword: Option<terms::KeywordId>,
    },
}

#[atomic_delegates]
impl ActivatedAbility {
    /// 113.6b: this ability functions only from `zone`.
    #[must_use]
    pub fn functions_in(self, zone: impl Into<terms::ZoneName>) -> Self {}

    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}

    #[must_use]
    pub const fn only_as_a_sorcery(self) -> Self {}

    /// 602.1b: "Activate only if …" is an activation instruction, not part of the effect.
    #[must_use]
    pub fn only_if(self, condition: impl Into<logic::Condition>) -> Self {}
}

#[rustfmt::skip]
impl ActivatedAbility {
    /// 702.177a: "Activate only once."
    #[must_use]
    pub const fn only_once(self) -> Self { self.with_limit(terms::ActivationLimit::Once) }

    /// 602.5b: "Activate only once each turn."
    #[must_use]
    pub const fn only_once_each_turn(self) -> Self { self.with_limit(terms::ActivationLimit::OnceEachTurn) }
}

#[atomic_delegates]
impl ActivatedAbility {
    #[must_use]
    pub(crate) const fn with_limit(self, limit: terms::ActivationLimit) -> Self {}
}
