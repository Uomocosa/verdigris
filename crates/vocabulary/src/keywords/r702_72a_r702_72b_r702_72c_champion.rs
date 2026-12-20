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
/// 702.72c: “championed” is not modelled. No card in the pool asks for it, so no state is kept
/// that nothing reads; add it when a card (Mistbind Clique) needs it.
///
/// 607.3. If, within a pair of linked abilities, one ability refers to a single object as “the
/// exiled card,” “a card exiled with [this object],” or a similar phrase, and the other ability
/// has exiled multiple cards (usually because it was copied), the ability refers to each of the
/// exiled cards. If that ability performs any actions on “the” card, it performs that action on
/// each exiled card.
///
/// A copied champion trigger cannot be played yet, so several cards from one pair cannot arise;
/// the return `put` moves the first linked card only (see `r607_2a` Notes).
#[must_use]
pub fn champion(object: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::ChampionFilter(object), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.72/champion");

fn abilities(object: &terms::ChampionFilter) -> Vec<terms::Modification> {
    modifications![
        when(THIS.provided(ENTER), |_| {
            YOU.may(
                choose(
                    1,
                    (**object).clone() & controlled_by(YOU) & !logic::Filter::source(),
                )
                .then(|chosen| {
                    exile(chosen.object())
                        .then(|created| linked(created.new_object(), THIS, EXILED))
                }),
            )
            .otherwise(sacrifice_object(THIS))
        }),
        whenever(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
            put(linked_objects(EXILED))
                .from(ZoneName::Exile)
                .into(BATTLEFIELD.under(owner_of_linked(EXILED)))
        }),
    ]
}
