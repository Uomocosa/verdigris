use crate::prelude::*;

/// 702.141a Encore is an activated ability that functions while the card with encore is in a
/// graveyard.
///
/// “Encore [cost]” means “[Cost], Exile this card from your graveyard: For each opponent,
/// create a token that’s a copy of this card that attacks that opponent this turn if able.
/// The tokens gain haste. Sacrifice them at the beginning of the next end step. Activate only
/// as a sorcery.”
///
/// # Notes
///
/// 802.2. As the combat phase starts, the attacking player doesn’t choose an opponent to become
/// the defending player. Instead, all the attacking player’s opponents are defending players
/// during the combat phase.
///
/// Each round of the `for_each` creates its token for that opponent and tells it to attack
/// that opponent this turn if able: a `MustAttack { defender }` requirement (508.1d) naming
/// the round’s opponent, lasting until end of turn (611.2a), written
/// `must_attack_player(opponent).until_end_of_turn()` — a named requirement like provoke’s
/// `MustBlock` (702.39a), not a granted keyword. The engine has one defending player per
/// combat (506.2/507.1, see `r508_1a_declare_attackers`), so in a combat against a different
/// defending player the token cannot attack its own opponent and “if able” excuses it; the
/// 802.2 sentence above is the difference from the quoted rule.
///
/// “The tokens gain haste” states no duration, so it lasts until the end of the game (611.2a),
/// written `.for_the_rest_of_the_game()` as in unearth (702.84a); the tokens are sacrificed at the
/// beginning of the next end step regardless. The sacrifice is created with its token,
/// inside that round, as one delayed triggered ability per token instead of the one
/// for all the tokens; the same tokens are sacrificed at the beginning of the next
/// end step either way.
#[keyword("702.141/encore")]
pub fn encore(cost: logic::Mana) -> logic::Keyword {
    activated(
        cost & exile(THIS),
        for_each(OPPONENT, |opponent| {
            create(1, copy_of(THIS)).then(|tokens| {
                tokens.gain(haste()).for_the_rest_of_the_game().then(|_| {
                    tokens
                        .must_attack_player(opponent)
                        .until_end_of_turn()
                        .then(|_| delayed(at(the_next(END_STEP), |_| sacrifice(tokens))))
                })
            })
        }),
    )
    .functions_in(GRAVEYARD)
    .only_as_a_sorcery()
}
