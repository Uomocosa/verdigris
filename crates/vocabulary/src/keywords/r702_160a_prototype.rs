use crate::prelude::*;

/// 702.160a
///
/// Prototype is a static ability that appears on prototype cards that have a secondary set of
/// power, toughness, and mana cost characteristics. A player who casts a spell with prototype
/// can choose to cast that card “prototyped.” If they do, the alternative set of its power,
/// toughness, and mana cost characteristics are used. See 718, “Prototype Cards.”
///
/// # Notes
///
/// The cast is written in the card's words: `YOU.may(cast_prototyped(THIS)`
/// `.using(cost, power_toughness))` — 718.3: “the player chooses whether they cast
/// the card normally or cast it as a prototyped spell using the prototype keyword
/// ability”. It is not “rather than its mana cost”: no `rather_than(MANA_COST)`
/// appears. The builder carries the inset mana cost on the existing
/// alternative-cost carrier with `form: CastFormKind::Prototype`, which
/// `CastForm::for_alternative_cost` reads, never from this keyword's id. The
/// alternative power/toughness said by `.using(..)` are this keyword's parameters,
/// which `CardDefinition::prototype_abilities` reads back as a
/// `terms::PrototypeAbility` (checked against the parameters in the test below);
/// casting prototyped is `CastForm::Prototype`, whose considered definition is the
/// printed card with only that alternative set (718.3a–b), from hand. Prototyped is
/// a state on the spell
/// (`terms::Prototyped`) carried to the permanent it becomes, and removed on every other move,
/// so outside the stack and battlefield the card has only its normal characteristics (718.4).
/// Characteristics other than power, toughness, mana cost and colour are unchanged (718.5).
///
/// 718.3 As a player casts a prototype card, the player chooses whether they cast the card
/// normally or cast it as a prototyped spell using the prototype keyword ability (see rule
/// 702.160, “Prototype”).
///
/// 718.2a The existence and values of these alternative characteristics are part of the
/// object’s copiable values.
///
/// 718.3c If a prototyped spell is copied, the copy is also a prototyped spell. It has the
/// alternative power, toughness, and mana cost characteristics of the spell and not the normal
/// power, toughness, and mana cost characteristics of the card that represents the prototyped
/// spell. Any rule or effect that refers to a prototyped spell refers to the copy as well.
///
/// 718.3d If a permanent that was a prototyped spell is copied, the copy has the alternative
/// power, toughness, and mana cost characteristics of the permanent and not the normal power
/// and toughness characteristics of the card that represents that permanent. Any rule or effect
/// that refers to a permanent that was a prototyped spell refers to the copy as well.
///
/// `perform_copies` (707.10) puts `Prototyped` on a copy of a prototyped spell (718.3c), and
/// `copied_definition` copies a prototyped permanent with only its alternative characteristics
/// (718.3d), beside the face-down copy it already handled. No card in the pool copies a
/// prototype spell today (the copiers that copy the spell that has them — storm, demonstrate,
/// replicate, casualty, conspire — are on no prototype card, and every copy-target-spell card
/// copies only an instant or sorcery spell; grep of the test cards), so 718.3c has no
/// `MockGame` test yet; it is proven only by that carry plus the resolution path it feeds.
///
/// Differences: the prototyped cost is carried as an alternative cost from hand, so two
/// rulings are missed. Scryfall ruling 2022-10-14 (wotc): “The prototype ability functions
/// in any zone that the spell could be cast from” — here it is usable from hand only, the
/// words it misses. And: “Casting a prototyped spell isn't the same as casting it for an
/// alternative cost, and an alternative cost may be applied to a spell cast this way” —
/// here the prototyped form occupies the one alternative-cost slot (118.9a), so a second
/// alternative cost cannot be applied on top. No pool card reaches either case today (grep:
/// no effect lets a player cast a prototype card from a non-hand zone or without paying its
/// mana cost, other than cascade's library cast, which no fixture combines with a prototype
/// card), so neither has a `MockGame` test.
#[keyword(ID)]
pub fn prototype(cost: logic::Cost, power_toughness: terms::PowerToughness) -> logic::Keyword {
    YOU.may(cast_prototyped(THIS).using(cost, power_toughness))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.160a/prototype");

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::prototype;

    #[test]
    fn test_usage() {
        let keyword = prototype(cost![3, G, G], pt!(3, 5));
        assert_eq!(keyword.id, terms::KeywordId("702.160a/prototype"));
        assert_eq!(
            keyword.params::<(logic::Cost, terms::PowerToughness)>(),
            Some(&(cost![3, G, G], pt!(3, 5))),
            "702.160a: the inset mana cost and power/toughness are the alternative characteristics"
        );
        assert_eq!(keyword.abilities().len(), 1);
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost {
                form: terms::CastFormKind::Prototype,
                ..terms::AlternativeCost::mana_only(
                    terms::KeywordId("702.160a/prototype"),
                    cost![3, G, G],
                    terms::ZoneName::Hand
                )
            }),
            "702.160a: casting prototyped pays the inset mana cost, and says prototyped \
             on the cost"
        );
        let _ = logic::Cost::default();
    }
}
