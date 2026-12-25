use crate::prelude::*;
use crate::testing;

/// 702.174a
///
/// Gift is a keyword that represents two abilities. It is written “Gift a [something].” The
/// first ability is a static ability that functions while the card with gift is on the stack,
/// and the second is either an ability that functions while the card with gift is on the stack
/// or a triggered ability that functions while the card with gift is on the battlefield. The
/// first ability is always “As an additional cost to cast this spell, you may choose an
/// opponent.” Paying a spell’s gift cost follows the rules for paying additional costs in
/// rules 601.2b and 601.2f–h. The second ability depends on the [something] listed as well as
/// whether the object with the ability is a permanent or an instant or sorcery spell.
///
/// # See also
///
/// 702.174b On a permanent, the second ability represented by gift is “When this permanent
/// enters, if its gift cost was paid, [effect].” On an instant or sorcery spell, the second
/// ability represented by gift is “If this spell’s gift cost was paid, [effect].” The specific
/// effect is defined by the [something] listed.
///
/// 702.174j For instant and sorcery spells, the effect of a gift ability always happens before
/// any other spell abilities of the card. If the spell is countered or otherwise leaves the
/// stack before resolving, the gift effect doesn’t happen.
///
/// 702.174k If a spell’s controller declares the intention to pay a spell’s gift cost, that
/// spell’s gift was promised.
///
/// 702.174m If part of a spell’s ability has its effect only if its gift was promised, and
/// that part of the ability includes any targets, the spell’s controller chooses those targets
/// only if the gift was promised.
///
/// 702.174c Some effects trigger whenever a player gives a gift. Such an ability triggers
/// whenever an instant or sorcery spell that player controls whose gift cost was paid
/// resolves. It also triggers whenever the gift triggered ability of a permanent that player
/// controls resolves.
///
/// 702.174d “Gift a Food” means the effect is “The chosen player creates a Food token.”
///
/// 702.174e “Gift a card” means the effect is “The chosen player draws a card.”
///
/// 702.174f “Gift a tapped Fish” means the effect is “The chosen player creates a tapped 1/1
/// blue Fish creature token.”
///
/// 702.174g “Gift an extra turn” means the effect is “The chosen player takes an extra turn
/// after this one.”
///
/// 702.174h “Gift a Treasure” means the effect is “The chosen player creates a Treasure
/// token.”
///
/// 702.174i “Gift an Octopus” means the effect is “The chosen player creates an 8/8 blue
/// Octopus creature token.”
///
/// # Notes
///
/// The keyword carries both parts (`gift` below): the cost as an additional-cost ability
/// (`terms::AdditionalCost::choose_opponent`, one `CastCostPart::ChooseOpponent` part for an
/// opponent, chosen at 601.2e and paid at 601.2h by recording the chosen player on the spell
/// (`GiftPromisedTo`), so it cannot be responded to) and the given effect, one of the
/// `[something]` builders below (702.174d-i). The second ability (702.174b) is contributed as
/// a spell ability before the card's own instructions (`Modification::SpellBefore`), which is
/// the order 702.174j asks for, gated on `was_gift_promised` below (the paid marker read back
/// at 702.174k); a countered spell never resolves, so its gift effect never happens. The
/// chosen player is the `GIFT_RECIPIENT` reference the given effects act for. A gift-only
/// part's targets are written `only_if(was_gift_promised())` on the card.
///
/// Known bug: Into the Flood Maw's target is written with the wider gift filter (a nonland
/// permanent an opponent controls), so without promising the gift a noncreature permanent
/// can be targeted although 702.174b allows only a creature then; the ignored test
/// `casting_into_the_flood_maw_without_gift_cannot_target_an_artifact` in `r601_2h_pay`
/// records it. Fix: branch-aware target asking in `r601_2c` (702.174m) or a conditional
/// filter atom in the pick program.
///
/// Not covered: on a permanent the second ability is a triggered ability on entering
/// (702.174b, first sentence), and 702.174c's “whenever a player gives a gift” triggers have
/// no event here yet. “Gift a Treasure” (702.174h) has no builder: there is no “add one mana
/// of any color” effect for the Treasure token's ability (111.10a) yet. The recorded recipient
/// sits on the spell entity, so a permanent's entering trigger cannot read it back through the
/// zone change until the recipient joins the paid marker's look-back.
#[must_use]
pub fn gift(effect: impl Into<logic::Effect>) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        (
            terms::AdditionalCost::choose_opponent(ID, player() & controlled_by(OPPONENT)),
            effect.into(),
        ),
        abilities,
    )
}

fn abilities(params: &(terms::AdditionalCost, logic::Effect)) -> Vec<terms::Modification> {
    vec![
        terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
            params.0.clone(),
        )))),
        spell_ability_before(params.1.clone().if_(was_gift_promised()).otherwise(nothing())),
    ]
}

const ID: terms::KeywordId = terms::KeywordId("702.174a/gift");

/// “If this spell's gift cost was paid” (702.174b), read off this spell's paid marker.
#[must_use]
pub fn was_gift_promised() -> logic::Condition {
    cost(ID).was_paid()
}

/// “Gift a card” (702.174e): the effect is “The chosen player draws a card.”
#[must_use]
pub fn a_card() -> logic::Effect {
    draw(1).affected_by(GIFT_RECIPIENT)
}

/// “Gift a Food” (702.174d): the effect is “The chosen player creates a Food token.”
#[must_use]
pub fn a_food() -> logic::Effect {
    let created: logic::Effect = creates(1, testing::tokens::FOOD_TOKEN.definition).into();
    created.affected_by(GIFT_RECIPIENT)
}

/// “Gift a tapped Fish” (702.174f): the effect is “The chosen player creates a tapped 1/1 blue
/// Fish creature token.”
#[must_use]
pub fn a_tapped_fish() -> logic::Effect {
    let created: logic::Effect = creates(1, testing::tokens::FISH_TOKEN.definition).tapped().into();
    created.affected_by(GIFT_RECIPIENT)
}

/// “Gift an extra turn” (702.174g): the effect is “The chosen player takes an extra turn after
/// this one.”
#[must_use]
pub fn an_extra_turn() -> logic::Effect {
    take_an_extra_turn().affected_by(GIFT_RECIPIENT)
}

/// “Gift an Octopus” (702.174i): the effect is “The chosen player creates an 8/8 blue Octopus
/// creature token.”
#[must_use]
pub fn an_octopus() -> logic::Effect {
    let created: logic::Effect = creates(1, testing::tokens::OCTOPUS_TOKEN.definition).into();
    created.affected_by(GIFT_RECIPIENT)
}

const fn nothing() -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Nothing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = gift(a_card());
        assert_eq!(keyword.id, terms::KeywordId("702.174a/gift"));
        let card = cards::instant("Into the Flood Maw", cost![U]).keyword(keyword.clone());
        assert_eq!(
            card.additional_cast_costs(),
            vec![terms::AdditionalCost::choose_opponent(
                ID,
                player() & controlled_by(OPPONENT)
            )]
        );
        assert_eq!(was_gift_promised(), cost(ID).was_paid());
        let drawn = a_card();
        assert_eq!(drawn.affected, Some(terms::Subject::One(GIFT_RECIPIENT)));
        assert_eq!(drawn.kind, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
        let spell = keyword
            .abilities()
            .into_iter()
            .find_map(|modification| match modification {
                terms::Modification::SpellBefore(effect) => Some(*effect),
                _ => None,
            })
            .expect("gift contributes its spell ability");
        let terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } = &spell.kind
        else {
            panic!("gift builds a conditional spell ability");
        };
        assert_eq!(*when, was_gift_promised());
        assert_eq!(**then, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
        assert_eq!(**otherwise, terms::EffectKind::Nothing);
        assert_eq!(spell.affected, Some(terms::Subject::One(GIFT_RECIPIENT)));
        for effect in [a_food(), a_tapped_fish(), an_octopus(), an_extra_turn()] {
            assert_eq!(effect.affected, Some(terms::Subject::One(GIFT_RECIPIENT)));
        }
    }
}
