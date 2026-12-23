use crate::prelude::*;

/// 702.39a
///
/// Provoke is a triggered ability. “Provoke” means “Whenever this creature attacks, you
/// may choose to have target creature defending player controls block this creature this
/// combat if able. If you do, untap that creature.”
///
/// # Restates
///
/// 702.39b If a creature has multiple instances of provoke, each triggers separately.
///
/// # Notes
///
/// “Block this creature this combat if able” is the 509.1c requirement naming this
/// creature (`MustBlock { attacker: THIS }` on `DeclareBlocker`) lasting until end of
/// combat, applied to the chosen creature; the effect performer substitutes `THIS` with
/// the attacking creature, and `validate_blockers` rejects any declaration that does not
/// have the chosen creature block it while it could. “if you do, untap that creature” is
/// its follow-up in the same optional effect. The target filter is
/// `controlled_by(OPPONENT)`: the
/// filter grammar has no datalog-translatable "controlled by the attack event's player"
/// atom yet (`points_to::<Controller>(attack.player())` finds no candidates), so in a
/// multiplayer game creatures controlled by opponents other than the defending player
/// can be chosen too, which 702.39a's “target creature defending player controls”
/// does not allow. Recorded deviation; two-player games are exact.
#[must_use]
pub fn provoke() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.39/provoke");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(ATTACK), |_| {
        let victim = target(1, creature() & controlled_by(OPPONENT));
        YOU.may(victim.clone().must_block_this(THIS).until_end_of_combat() & victim.untap())
    })]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::provoke;

    #[test]
    fn provoke_ability_matches_its_definition() {
        assert_eq!(provoke().id, terms::KeywordId("702.39/provoke"));
        assert_eq!(provoke().abilities().len(), 1);
    }
}
