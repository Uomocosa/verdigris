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
/// The engine has one defending player per combat (506.2/507.1, see `r508_1a_declare_attackers`),
/// so “attacks that opponent this turn if able” cannot name each token’s own opponent today: the
/// recorded difference from the quoted rule is that a per-opponent requirement is not modelled.
///
/// The “attacks that opponent this turn if able” requirement is applied to the created tokens
/// as a continuous effect of the resolving ability lasting this turn (611.2a), written
/// `must_attack().until_end_of_turn()`: a bare `Modification::Rule` requirement
/// (`RuleChange { Attack, Must }`, read at 508.1d) carried by the generic lasting-effect
/// transport, not a granted keyword (there is no keyword for it in CR 702). What is still
/// missing is “that opponent”: `RuleChange { Attack, Must }` cannot name which opponent each
/// token attacks, so the requirement binds the tokens to attack if able, without naming the
/// opponent each one was created for — the difference from the quoted rule recorded above.
///
/// “The tokens gain haste” states no duration, so it lasts until the end of the game (611.2a),
/// written `.until_end_of_game()` as in unearth (702.84a); the tokens are sacrificed at the
/// beginning of the next end step regardless.
#[must_use]
pub fn encore(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.141/encore");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & exile_this(),
            creates_copy_of(count(player() & controlled_by(OPPONENT)), THIS).then(
                |created| created.tokens().gain(haste()).until_end_of_game()
                    & created.tokens().must_attack().until_end_of_turn()
                    & delayed(at(the_next(END_STEP), move |_| {
                        sacrifice_objects(created.tokens())
                    }))
            ),
        )
        .from(GRAVEYARD)
        .only_as_a_sorcery()
    ]
}
