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
/// The condition is carried as the keyword’s parameter. This engine has no deck-construction
/// phase and no starting-deck object (a `MockGame` setup’s `.companion(..)` placement is the
/// 103.2b reveal), so the condition is not evaluated against a deck here; fixtures state the
/// printed condition over the library (see `Kaheera`’s fixture for the approximation and its
/// gap). The in-game part is the special action written above
/// (`special_action(pay {3}, put(THIS).into(HAND.of(YOU)))`, run by the generic 116.2 rule
/// `Rules::special_action_move`); its legality reads the written `only_if` through the
/// generic special-action legality — “once during the game” (702.139a) is written as
/// `THIS.is(REVEALED_COMPANION)`, the designation the zone change drops (702.139c) — and
/// `r116_2g_companion_special_action` keeps only its `Did`/`Rejected`. Outside the game
/// is not a zone (400.11), so it names no `functions_in`.
#[keyword(ID)]
pub fn companion(condition: logic::Condition) -> logic::Keyword {
    special_action(pay(cost![3]), put(THIS).into(HAND.of(YOU)))
        .only_if(active_player(YOU) & main_phase() & stack_empty() & THIS.is(REVEALED_COMPANION))
}

const ID: terms::KeywordId = terms::KeywordId("702.139/companion");
