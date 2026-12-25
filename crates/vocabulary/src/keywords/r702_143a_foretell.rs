use crate::events;
use crate::prelude::*;

/// 702.143a
///
/// Foretell is a keyword that functions while the card with foretell is in a player’s hand.
/// Any time a player has priority during their turn, that player may pay {2} and exile a card
/// with foretell from their hand face down. That player may look at that card as long as it
/// remains in exile. They may cast that card after the current turn has ended by paying any
/// foretell cost it has rather than paying that spell’s mana cost. Casting a spell this way
/// follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.143b Exiling a card using its foretell ability is a special action, which doesn’t use
/// the stack. See rule 116, “Special Actions.”
///
/// 702.143c If an effect refers to foretelling a card, it means performing the special action
/// associated with a foretell ability. If an effect refers to a card or spell that was foretold,
/// it means a card put in the exile zone as a result of the special action associated with a
/// foretell ability, or a spell that was a foretold card before it was cast, even if it was
/// cast for a cost other than a foretell cost.
///
/// 702.143d If an effect states that a card in exile becomes foretold, that card becomes a
/// foretold card. That effect may give the card a foretell cost. That card’s owner may look at
/// that card as long as it remains in exile and it may be cast for any foretell cost it has
/// after the turn it became a foretold card has ended, even if the resulting spell doesn’t have
/// foretell.
///
/// 702.143e If a player owns multiple foretold cards in exile, they must ensure that those cards
/// can be easily differentiated from each other and from any other face-down cards in exile
/// which that player owns. This includes knowing both the order in which those cards were put
/// into exile and any foretell costs other than their printed foretell costs those cards may
/// have.
///
/// 702.143f If a player leaves the game, all face-down foretold cards that player owns must be
/// revealed to all players. At the end of each game, all face-down foretold cards must be
/// revealed to all players.
///
/// # Notes
///
/// The special action (`r116_2h_foretell_special_action`) pays {2} and exiles the card face
/// down, marking the new object [`FORETOLD`]; the cast from exile is the graveyard-shape
/// permission (`THIS.may_be_cast_from(terms::OwnedZoneName::new(terms::ZoneName::Exile)).if_(..)`,
/// the escape shape, 702.138a) plus the alternative cost as an ability of the spell
/// (`YOU.may(pay(..)).rather_than(MANA_COST)` from exile, the foretell cost, 702.143a's “after the
/// current turn has ended” as its condition), taken through the ordinary announced-alternative-cost
/// path (601.2b, 601.2f–h). `CardDefinition::foretell_abilities` reads the cost back from the
/// keyword's parameter and this ability, so the special-action legality keeps the shape it had. The
/// cast has no main-phase or empty-stack condition of its own: a foretold
/// spell is cast under its own timing rules, so an instant may be cast on the next player's
/// turn and a sorcery waits for its controller's main phase (702.143a; Scryfall ruling
/// 2021-02-05 on foretell timing).
///
/// “Exile a card … face down” (702.143a) and 406.3 are represented by the [`FORETOLD`]
/// designation on the exiled object, not by the battlefield `FaceDown` status (708.2a): that
/// status lists 708.2a characteristics, while 406.3a says “A card exiled face down has no
/// characteristics”. The cast condition’s “in the caster’s exile” is 702.143a’s “That player
/// may look at that card as long as it remains in exile” together with 406.3b’s “A player may
/// cast such a spell only if they are allowed to look at the face-down card in exile”; and
/// 406.3a’s “the card is turned face up just before the player announces that they are playing
/// the card” needs no step here, because the zone move that casts the spell makes the spell a
/// new object without the designation’s exile status (400.7, 406.3a).
///
/// 702.143d is not modelled: no effect makes an exiled card foretold or gives it a foretell
/// cost. 702.143e’s differentiation of several foretold cards and 702.143f’s reveal when a
/// player leaves the game or the game ends are player duties the headless engine does not
/// model (each foretold card stays a separate object with its own designation). No printed
/// foretell cost has {X} (Scryfall search for foretell cards, checked for this job), so the
/// cast never needs a variable payment.
#[keyword("702.143a/foretell")]
pub fn foretell(foretell_cost: logic::Cost) -> logic::Keyword {
    THIS.may_be_cast_from(terms::OwnedZoneName::new(terms::ZoneName::Exile))
        .if_(foretold_castable());
    YOU.may(pay(foretell_cost))
        .rather_than(MANA_COST)
        .from(terms::ZoneName::Exile)
        .if_(foretold_castable())
}

/// 702.143a/143c: a foretold card is one exiled by the foretell special action (or made
/// foretold by an effect, 702.143d), marked on the new object the exile move creates.
pub const FORETOLD: terms::Designation = terms::Designation("702.143c/foretold");

/// 702.143a: “cast that card after the current turn has ended”, resolved against the cast; the
/// card must be in the caster’s exile (406.3b: only its owner may look at it there).
fn foretold_castable() -> logic::Condition {
    events::Cast::SPELL
        .is_in(terms::OwnedZoneName::new(terms::ZoneName::Exile).of(events::Cast::CASTER))
        & logic::Condition::HasDesignation(FORETOLD).of(events::Cast::SPELL)
        & !foretold_this_turn()
}

fn foretold_this_turn() -> logic::Condition {
    happened(MOVE_TO_ZONE & zone_is(EXILE).of(events::MoveToZone::TO))
        .at(events::MoveToZone::OBJECT)
        .this_turn()
        .of(events::Cast::SPELL)
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::foretell;

    #[test]
    fn test_usage() {
        let keyword = foretell(cost![1, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.143a/foretell"));
        let cast = keyword.alternative_cost().unwrap();
        assert_eq!(cast.id, terms::KeywordId("702.143a/foretell"));
        assert_eq!(cast.mana, cost![1, U]);
        assert_eq!(cast.from, terms::ZoneName::Exile);
        assert!(cast.condition.is_some());
        assert_eq!(keyword.abilities().len(), 2);
    }
}
