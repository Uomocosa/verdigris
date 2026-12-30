use crate::prelude::*;

/// 702.139a
///
/// Companion is a keyword ability that functions outside the game. It’s written as
/// “Companion—[Condition].” Before the game begins, you may reveal one card you own from
/// outside the game with a companion ability whose condition is fulfilled by your starting
/// deck. (See rule 103.2b.) Once during the game, any time you have priority and the stack is
/// empty, but only during a main phase of your turn, you may pay {3} and put that card into
/// your hand. This is a special action that doesn’t use the stack (see rule 116.2g). This is a
/// change from previous rules.
///
/// # See also
///
/// 702.139b If a companion ability refers to your starting deck, it refers to your deck after
/// you’ve set aside any sideboard cards. In a Commander game, this is also before you’ve set
/// aside your commander.
///
/// # Notes
///
/// Before the game begins, the first line below is 103.2b/702.139a’s reveal:
/// `YOU.may(reveal_companion(condition))` — you may reveal this card you own from outside
/// the game, only if your starting deck fulfils the printed condition it carries
/// (103.2b: “A player may reveal no more than one card this way, and they may do so only
/// if their deck fulfills the condition”). It is carried as data
/// (`Modification::RevealCompanion`, read by `CardDefinition::companion_condition`),
/// never by this keyword’s id, because the reveal happens before the game begins,
/// when no in-game pipeline runs: the placement that puts the chosen card outside
/// the game (a `MockGame` setup’s `.companion(..)` placement) reads what is written
/// and marks it `REVEALED_COMPANION` only when the starting deck fulfils the
/// condition, exactly as 103.2b says (“only if their deck fulfills the
/// condition”): the placement evaluates the printed condition
/// (`CardDefinition::companion_condition`) against the starting deck the setup
/// was given, and a deck that does not fulfil it is placed outside the game
/// unrevealed. This engine has no deck-construction phase and no
/// starting-deck object, so fixtures state the printed condition over the
/// library (see `Kaheera`’s fixture for the approximation: its cards are asked
/// as cards in the library, which is what the deck becomes, 401.1).
///
/// The in-game part is the special action written below
/// (`special_action(pay {3}, put(THIS).into(HAND.of(YOU)))`, run by the generic 116.2 rule
/// `Rules::special_action_move`); its legality reads the written `only_if` through the
/// generic special-action legality — “once during the game” (702.139a) is written as
/// `THIS.is(REVEALED_COMPANION)`, the designation the zone change drops (702.139c) — and
/// `r116_2g_companion_special_action` keeps only its `Did`/`Rejected`. Outside the game
/// is not a zone (400.11), so it names no `functions_in`.
#[keyword(ID)]
pub fn companion(condition: logic::Condition) -> logic::Keyword {
    YOU.may(reveal_companion(condition));
    special_action(pay(cost![3]), put(THIS).into(HAND.of(YOU)))
        .only_if(active_player(YOU) & main_phase() & stack_empty() & THIS.is(REVEALED_COMPANION))
}

const ID: terms::KeywordId = terms::KeywordId("702.139/companion");
