use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 702.160a
///
/// Prototype is a static ability that appears on prototype cards that have a secondary set of
/// power, toughness, and mana cost characteristics. A player who casts a spell with prototype
/// can choose to cast that card “prototyped.” If they do, the alternative set of its power,
/// toughness, and mana cost characteristics are used. See 718, “Prototype Cards.”
///
/// # See also
///
/// 718.1. Prototype cards have a two-part frame, with a smaller frame inset below the type line
/// of the card. The inset frame contains the prototype keyword ability as well as a second set
/// of power, toughness, and mana cost characteristics.
///
/// 718.2. The mana cost, power, and toughness in the inset frame represent alternative
/// characteristics that the object may have while it is a spell or while it is a permanent on
/// the battlefield. The card’s normal characteristics appear as usual.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrototypeAbility {
    /// The keyword granting this form (702.160a prototype).
    pub id: terms::KeywordId,
    /// 702.160a: the alternative mana cost, paid rather than the printed mana cost.
    pub cost: logic::Mana,
    /// 702.160a: the alternative power and toughness.
    pub power_toughness: terms::PowerToughness,
}

impl PrototypeAbility {
    #[must_use]
    pub const fn new(
        id: terms::KeywordId,
        cost: logic::Mana,
        power_toughness: terms::PowerToughness,
    ) -> Self {
        Self {
            id,
            cost,
            power_toughness,
        }
    }
}

#[atomic_delegates]
impl PrototypeAbility {
    /// 718.3b: the printed card with only its alternative set of power, toughness, and mana
    /// cost characteristics. Colour is read from that mana cost (105.2), so no stated colour
    /// survives; every other characteristic is unchanged (718.5).
    #[must_use]
    pub fn prototyped_definition(&self, printed: &logic::CardDefinition) -> logic::CardDefinition {}

    /// The alternative cost this ability grants from hand, in the shape the cast machinery
    /// pays (118.9).
    #[must_use]
    pub fn alternative_cost(&self) -> terms::ActionCost {}
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::pt;
    use crate::terms;

    use super::PrototypeAbility;

    #[test]
    fn test_usage() {
        let ability = PrototypeAbility::new(
            terms::KeywordId("702.160a/prototype"),
            cost![3, G, G],
            pt!(3, 5),
        );
        assert_eq!(ability.id, terms::KeywordId("702.160a/prototype"));
        assert_eq!(ability.cost, cost![3, G, G]);
        assert_eq!(ability.power_toughness, pt!(3, 5));
        let printed = cards::artifact_creature("Rust Goliath", cost![10], pt!(10, 10));
        let prototyped = ability.prototyped_definition(&printed);
        assert_eq!(prototyped.cost, cost![3, G, G]);
        assert_eq!(prototyped.power_toughness, Some(pt!(3, 5)));
        assert_eq!(prototyped.colors(), vec![terms::Color::Green]);
        assert_eq!(
            prototyped.type_line.types,
            vec![terms::CardType::Artifact, terms::CardType::Creature],
            "718.5: other characteristics remain the same"
        );
        assert_eq!(
            ability.alternative_cost(),
            terms::ActionCost {
                form: terms::CastFormKind::Prototype,
                prototype_power_toughness: Some(pt!(3, 5)),
                ..terms::ActionCost::mana_only(
                    terms::KeywordId("702.160a/prototype"),
                    cost![3, G, G],
                    terms::ZoneName::Hand
                )
            },
            "702.160a: prototype says its form on its cost"
        );
        assert_eq!(
            printed.cost,
            cost![10],
            "718.4: the printed card is unchanged"
        );
    }
}
