use crate::prelude::*;

/// 702.94a
///
/// Miracle is a static ability linked to a triggered ability. (See rule 603.11.) “Miracle
/// [cost]” means “You may reveal this card from your hand as you draw it if it’s the first card
/// you’ve drawn this turn. When you reveal this card this way, you may cast it by paying [cost]
/// rather than its mana cost.”
///
/// # See also
///
/// 702.94b If a player chooses to reveal a card using its miracle ability, they play with that
/// card revealed until that card leaves their hand, that ability resolves, or that ability
/// otherwise leaves the stack. (See rule 701.20a.)
///
/// # Notes
///
/// The reveal choice is asked at the draw (the miracle rule in the rule engine, on the
/// `Did<Draw>`), before the next draw of the same instruction; accepting it marks the card
/// `MIRACLE_REVEALED` and only then does this linked triggered ability (603.11, 607.2h) go on
/// the stack. Casting is a second choice when that trigger resolves (608.2g), through the
/// cast-during-resolution handler. The lasting revealed state of 702.94b is not modelled: the
/// engine has no revealed state (the same gap transmute, amplify and ripple record), so the
/// card is not marked revealed for other players while the trigger is on the stack.
#[must_use]
pub fn miracle(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.94a/miracle");

/// 702.94a: revealed as it was drawn ("You may reveal this card from your hand as you draw
/// it"), the mark the linked triggered ability waits for.
pub const MIRACLE_REVEALED: terms::Designation = terms::Designation("702.94a/miracle-revealed");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        when(
            player().provided(
                DRAW & is(THIS).of(events::Draw::DRAWN)
                    & THIS.is(FIRST_CARD_DRAWN_THIS_TURN)
                    & THIS.is(MIRACLE_REVEALED)
            ),
            |_| cast_for(terms::AlternativeCost::mana_only(
                ID,
                cost,
                terms::ZoneName::Hand
            ))
            .object_from(THIS),
        )
        .functions_in(terms::ZoneName::Hand),
    ]
}
