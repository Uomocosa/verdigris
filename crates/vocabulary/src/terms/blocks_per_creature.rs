use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 509.1a
///
/// The defending player chooses which creatures they control, if any, will block. The chosen
/// creatures must be untapped and they can’t also be battles. For each of the chosen creatures, the
/// defending player chooses one creature for it to block that’s attacking that player, a
/// planeswalker they control, or a battle they protect.
pub struct BlocksPerCreature;

#[rustfmt::skip]
impl ValueRule for BlocksPerCreature {
    const ID: terms::RuleId = terms::RuleId("509.1a/blocks-per-creature");
    fn default() -> logic::Limit { logic::Limit::At(1) }
}
