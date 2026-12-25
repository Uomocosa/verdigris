use crate::events;
use crate::prelude::*;

/// 702.133a
///
/// Jump-start appears on some instants and sorceries. It represents two static abilities: one that
/// functions while the card is in a player’s graveyard and another that functions while the card
/// is on the stack. “Jump-start” means “You may cast this card from your graveyard if the
/// resulting spell is an instant or sorcery spell by discarding a card as an additional cost to
/// cast it” and “If this spell was cast using its jump-start ability, exile this card instead of
/// putting it anywhere else any time it would leave the stack.” Casting a spell using its
/// jump-start ability follows the rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The first static ability is written as the CR writes it: the permission to cast from the
/// graveyard, if the resulting spell is an instant or sorcery (`THIS.may_be_cast_from(GRAVEYARD)`
/// with that condition, a waiver on `events::cast::NOT_IN_HAND` when the spell is in its
/// caster's graveyard), carries the additional cost tied to that zone (discard a card, 701.9a).
/// Because the cost is additional (118.8), it stacks on the mana cost or on any alternative
/// cost paid (601.2f: “The total cost is the mana cost or alternative cost …, plus all
/// additional costs”); because it is tied to the graveyard, a cast from hand is not offered
/// it, and declining it on a graveyard cast that paid no alternative cost aborts the cast —
/// the permission to cast from there was this ability's (601.3). The second static ability is
/// a stack replacement: if jump-start was paid, the spell is exiled instead of being put
/// anywhere else when it would leave the stack (P6-4).
#[must_use]
pub fn jump_start() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.133a/jump-start");

fn abilities() -> Vec<terms::Modification> {
    let mut abilities = THIS
        .may_be_cast_from(GRAVEYARD)
        .if_(events::Cast::SPELL.is_a(instant() | sorcery()))
        .with(additional_cost(ID).may(terms::CastCostPart::discard_from_hand(1)));
    abilities.push(
        // 702.133a: "If this spell was cast using its jump-start ability, exile this card instead
        // of putting it anywhere else any time it would leave the stack."
        if_(THIS)
            .would(leave(STACK) & !put_into(EXILE))
            .when(cost(ID).was_paid())
            .instead(exile(THIS))
            .modification,
    );
    abilities
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::jump_start;

    #[test]
    fn test_usage() {
        let keyword = jump_start();
        assert_eq!(keyword.id, terms::KeywordId("702.133a/jump-start"));
        assert_eq!(keyword.alternative_cost(), None);
        let additional = keyword.additional_cost().unwrap();
        assert_eq!(additional.id, terms::KeywordId("702.133a/jump-start"));
        assert_eq!(additional.mana, logic::Cost::default());
        assert_eq!(additional.from, Some(terms::ZoneName::Graveyard));
        assert_eq!(
            additional.parts,
            vec![terms::CastCostPart::discard_from_hand(1)]
        );
    }
}
