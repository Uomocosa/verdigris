use crate::logic;
use crate::terms;

/// A change to an object's characteristics applied in a layer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Layered {
    ModifyPT {
        power: i32,
        toughness: i32,
    },
    GainKeyword(logic::Keyword),
    LoseKeyword(logic::Keyword),
    /// 613.1f Layer 6: Ability-adding effects, keyword counters, ability-removing effects, and
    /// effects that say an object can’t have an ability are applied.
    ///
    /// 113.10. Effects can add or remove abilities of objects.
    ///
    /// The whole list is one effect, so it shares one timestamp (613.7); its abilities are
    /// added in list order.
    GainAbilities(Vec<logic::Ability>),
    /// 702.165a: "it also gains the non-backup abilities of this creature printed
    /// below this one until end of turn", written as data in backup's own effect.
    /// The engine fills it with that list (excepting backup) where it expands the
    /// keyword from the object's current text (`Keyword::abilities_with_instance`,
    /// after `with_present_text` trimmed it); unfilled it gains nothing, which is
    /// a granted backup (702.165c: only printed abilities are granted).
    GainAbilitiesPrintedBelow,
    BecomeColor(Vec<terms::Color>),
    /// 613.1b Layer 2: Control-changing effects are applied.
    ///
    /// `player` is the controller the effect gives the object, resolved when the effect
    /// is created (608.2h). The layer pass writes `cards::Controller` from this.
    GainControl(terms::PlayerId),
    /// 613.1d, 205.3m: the object is every creature type (702.73a).
    BecomeEveryCreatureType,
    /// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
    /// an object’s card type, subtype, and/or supertype.
    ///
    /// 205.1a: the object stops having the given card types (“While attached, this isn't a
    /// creature”, 702.151b). Subtypes correlated with a removed type are removed too unless a
    /// remaining card type has them.
    LoseTypes(Vec<terms::CardType>),
    /// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
    /// an object’s card type, subtype, and/or supertype.
    ///
    /// The object gains the given supertypes, card types and subtypes. How prior types and
    /// subtypes are treated is the `retention` (205.1b); prior supertypes are retained.
    BecomeTypes {
        supertypes: Vec<terms::Supertype>,
        types: Vec<terms::CardType>,
        subtypes: Vec<terms::SubtypeId>,
        retention: terms::BecomeTypesRetention,
    },
    /// 613.4b Layer 7b: Effects that set power and/or toughness to a specific number or
    /// value are applied. Effects that refer to the base power and/or toughness of a
    /// creature apply in this layer.
    SetPowerToughness {
        power: i32,
        toughness: i32,
    },
}

impl Layered {
    /// The (layer, sublayer) this change applies in (613.1, 613.4), for ordering
    /// continuous effects (613.7 orders effects with the same rank by timestamp).
    #[must_use]
    pub const fn layer(&self) -> (u8, u8) {
        match self {
            Self::GainControl(_) => (2, 0),
            Self::BecomeTypes { .. } | Self::BecomeEveryCreatureType | Self::LoseTypes(_) => (4, 0),
            Self::BecomeColor(_) => (5, 0),
            Self::GainKeyword(_)
            | Self::LoseKeyword(_)
            | Self::GainAbilities(_)
            | Self::GainAbilitiesPrintedBelow => (6, 0),
            Self::SetPowerToughness { .. } => (7, 1),
            Self::ModifyPT { .. } => (7, 2),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::Layered;

    #[test]
    fn test_usage() {
        assert_eq!(
            Layered::GainControl(terms::PlayerId(bevy::prelude::Entity::PLACEHOLDER)).layer(),
            (2, 0)
        );
        assert_eq!(
            Layered::BecomeTypes {
                supertypes: Vec::new(),
                types: Vec::new(),
                subtypes: Vec::new(),
                retention: terms::BecomeTypesRetention::RetainAll,
            }
            .layer(),
            (4, 0)
        );
        assert_eq!(Layered::BecomeEveryCreatureType.layer(), (4, 0));
        assert_eq!(
            Layered::LoseTypes(vec![terms::CardType::Creature]).layer(),
            (4, 0),
            "613.1d"
        );
        assert_eq!(Layered::BecomeColor(Vec::new()).layer(), (5, 0));
        assert_eq!(
            Layered::GainKeyword(logic::Keyword::from_plain(
                terms::KeywordId("test/layered"),
                vec![],
            ))
            .layer(),
            (6, 0)
        );
        assert_eq!(Layered::GainAbilities(Vec::new()).layer(), (6, 0), "613.1f");
        assert_eq!(
            Layered::SetPowerToughness {
                power: 0,
                toughness: 0
            }
            .layer(),
            (7, 1),
            "613.4b"
        );
        assert_eq!(
            Layered::ModifyPT {
                power: 1,
                toughness: 1
            }
            .layer(),
            (7, 2),
            "613.4c"
        );
    }
}
