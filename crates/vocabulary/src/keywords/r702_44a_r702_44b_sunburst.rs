use crate::prelude::*;

/// 702.44a
///
/// Sunburst is a static ability that functions as an object is entering the battlefield.
/// “Sunburst” means “If this object is entering as a creature, ignoring any type-changing
/// effects that would affect it, it enters with a +1/+1 counter on it for each color of mana
/// spent to cast it. Otherwise, it enters with a charge counter on it for each color of mana
/// spent to cast it.”
///
/// 702.44b Sunburst adds counters only if the object with sunburst is entering the battlefield
/// from the stack as a resolving spell and only if one or more colored mana was spent on its
/// costs, including additional or alternative costs.
///
/// # Notes
///
/// 702.44c: “Sunburst can also be used to set a variable number for another ability. If the
/// keyword is used in this way, it doesn’t matter whether the ability is on a creature spell
/// or on a noncreature spell.” No card in the pool uses sunburst that way (grep `sunburst`
/// over the test cards: only Skyreach Manta and Clearwater Goblet), so only the entering
/// counters are modelled.
/// 702.44d: “If an object has multiple instances of sunburst, each one works separately.”
/// Two instances on one permanent each apply: `replacements` lets a source apply a change once
/// per matching instance (`mtds/rules/replacements.rs`), and the keyword is `per_instance()`.
///
/// The count is the colors taken from the caster's pool at 601.2h
/// (`stack::ColorsOfManaSpent`, recorded in `mtds/cost_payment/pay_total_cost.rs`): generic
/// mana counts in the color it was taken as, colorless mana is no color (105.1). Mana paid
/// before the pool — a creature tapped for convoke/improvise (702.51a/702.126a) or life for
/// a Phyrexian symbol (107.4f) — is not in that record yet, so a sunburst spell paid that
/// way undercounts; ordered there in `r601_2h_pay.rs` # Notes. No card in the pool is both
/// sunburst and convoke/improvise or has a Phyrexian symbol (grep the fixtures).
#[must_use]
pub fn sunburst() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.44/sunburst");

/// 702.44a: “If this object is entering as a creature … it enters with a +1/+1 counter … for each
/// color … Otherwise, it enters with a charge counter … for each color.” The type is the entering
/// object's (`MoveToZone::OBJECT`), read when the move is replaced.
fn abilities() -> Vec<terms::Modification> {
    let entering_as_creature = card_type(terms::CardType::Creature).of(events::MoveToZone::OBJECT);
    modifications![
        enters_with(colors_of_mana_spent() * PLUS_ONE_PLUS_ONE).if_(entering_as_creature.clone()),
        enters_with(colors_of_mana_spent() * CHARGE)
            .if_(logic::Condition::Not(Box::new(entering_as_creature))),
    ]
}
