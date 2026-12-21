use crate::prelude::*;

/// 702.59a
///
/// Recover is a triggered ability that functions only while the card with recover is in a
/// player’s graveyard. “Recover [cost]” means “When a creature is put into your graveyard from the
/// battlefield, you may pay [cost]. If you do, return this card from your graveyard to your hand.
/// Otherwise, exile this card.”
///
/// # Notes
///
/// Garza's Assassin's "Pay half your life, rounded up" is not a representable cost (`logic::Cost`
/// is mana only); its reminder also says "another creature" where 702.59a says "a creature". The
/// CR decides.
///
/// "Your graveyard" is the graveyard of the ability's controller (603.3a, 108.4a: a graveyard card
/// has no controller, so its owner controls the ability): a creature you control but don't own
/// goes to its owner's graveyard (400.3) and doesn't trigger yours. Act of Treason steals the
/// creature in `a_stolen_creature_dying_triggers_only_its_owners_recover`
/// (`crates/rule-engine/__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`).
///
/// If this card has left the graveyard before the ability resolves, it is a new object (400.7) and
/// nothing happens to it: the player is still asked the may (608.2d) and pays if they accept
/// (118.12), but `put(THIS).from(GRAVEYARD)` finds it in no graveyard. No pool card exiles a
/// targeted card from a graveyard in response, so that case has no test either.
///
/// A creature that dies at the same time as the card with recover is put into the graveyard: no
/// pool card reaches it (the only creature with recover, Garza's Assassin, can't be written yet).
#[must_use]
pub fn recover(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.59a/recover");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        when((creature() & owned_by(YOU)).provided(DIE), |_| {
            YOU.may(pay(cost).object_from(THIS) & put(THIS).from(GRAVEYARD).into(HAND.of(YOU)))
                .otherwise(exile(THIS))
        },)
        .functions_in(GRAVEYARD)
    ]
}
