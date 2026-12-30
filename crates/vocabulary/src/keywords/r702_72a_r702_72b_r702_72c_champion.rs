use crate::prelude::*;

/// 702.72a
///
/// Champion represents two triggered abilities. “Champion an [object]” means “When this
/// permanent enters, sacrifice it unless you exile another [object] you control” and “When this
/// permanent leaves the battlefield, return the exiled card to the battlefield under its owner’s
/// control.”
///
/// 702.72b The two abilities represented by champion are linked. See rule 607, “Linked Abilities.”
///
/// 702.72c A permanent is “championed” by another permanent if the latter exiles the former as the
/// direct result of a champion ability.
///
/// # Restates
///
/// 607.2k The two abilities represented by the champion keyword are linked abilities. See rule
/// 702.72, “Champion.”
///
/// 118.12a Some spells, activated abilities, and triggered abilities read, “[Do something] unless
/// [a player does something else].” This means the same thing as “[A player may do something
/// else]. If [that player doesn’t], [do something].”
///
/// # Notes
///
/// 702.72c: “championed” is modelled as `CHAMPIONED` (below).
///
/// 607.3. If, within a pair of linked abilities, one ability refers to a single object as “the
/// exiled card,” “a card exiled with [this object],” or a similar phrase, and the other ability
/// has exiled multiple cards (usually because it was copied), the ability refers to each of the
/// exiled cards. If that ability performs any actions on “the” card, it performs that action on
/// each exiled card.
///
/// A copied champion trigger cannot be played yet, so several cards from one pair cannot arise
/// that way; if they did, the return `put` would act on each (see `r607_2a` Notes).
///
/// 118.12a, accepted and then nothing to exile: the player says yes, and the one chosen card
/// leaves before the exile happens. The choice then finds nothing, nothing is exiled, and the
/// sacrifice is not taken either. No priority window exists inside that resolution, so no play
/// reaches it today; record a test when one does.
#[keyword("702.72/champion")]
pub fn champion(object: logic::Filter) -> logic::Keyword {
    when(THIS.provided(ENTER), |_| {
        sacrifice(THIS).unless(YOU.exile(one(another(object) & controlled_by(YOU))))
    });
    when(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
        put(cards_exiled_with(THIS)).from(EXILE).into(BATTLEFIELD.under(OWNER))
    })
}

/// “Championed” (702.72c).
///
/// # Notes
///
/// “As the direct result of a champion ability” is `by_ability(CHAMPION)`: a resolving
/// champion ability writes its keyword id as the exile move's `cause` (608.2), so a third
/// permanent watching another permanent’s champion exile triggers too, and a linked exile by
/// another ability does not.
pub const CHAMPIONED: logic::Definition<events::MoveToZone> =
    logic::Definition::new(CHAMPIONED_ID, default);

const CHAMPIONED_ID: terms::DefinitionId = terms::DefinitionId("702.72c/championed");

fn default() -> logic::Definition {
    (put_into(EXILE) & by_ability(CHAMPION)).into()
}
