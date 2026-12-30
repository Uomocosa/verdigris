use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 701.17a For a player to mill a number of cards, that player puts that many cards from the top
/// of their library into their graveyard.
///
/// # See also
///
/// 701.17b A player can’t mill a number of cards greater than the number of cards in their
/// library. If given the choice to do so, they can’t choose to take that action. If instructed
/// to do so, they mill as many as possible. Similarly, the player can’t pay a cost that includes
/// milling a number of cards greater than the number of cards in their library.
///
/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger event, that
/// ability automatically triggers. The ability doesn’t do anything at this point.
///
/// 603.2c An ability triggers only once each time its trigger event occurs. However, it can
/// trigger repeatedly if one event contains multiple occurrences.
///
/// 603.2h An ability triggers only if its trigger event actually occurs. An event that’s
/// prevented or replaced won’t trigger anything.
///
/// # Notes
///
/// The mill’s performer writes one `Did<Mill>` per mill, carrying the amount instructed, so a
/// “whenever [a player] mills” ability triggers once for that mill (603.2c), not once per card
/// put into the graveyard. A mill of 0 cards puts no card anywhere, so it pushes nothing here,
/// as a gain of 0 life writes no `Did<GainLife>` (119.9).
///
/// Whether instructed to mill from an empty library — where 701.17b’s “as many as possible” is
/// zero — is a mill event at all, the cited text does not settle: 701.17b caps the number put
/// into the graveyard but never says whether putting none still occurred, and unlike 119.9 for
/// life gain it has no sentence saying no event occurred. This system follows the `Did` as
/// written, so such a mill triggers; telling the cards actually milled from the amount
/// instructed needs the actual count on `events::Mill`, which today carries only the player, the
/// instructed amount and the cause (a follow-up, with a source for the same reason).
pub fn r701_17a_mill_triggers(
    mut mills: MessageReader<Did<events::Mill>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for mill in mills.read() {
        count = count.saturating_add(1);
        if mill.amount > 0 {
            queue.push_provided(&**mill, sources.iter(), &answers);
        }
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "Mill",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn a_mill_with_no_watcher_puts_no_trigger_on_the_stack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([TOME_SCOUR]).mana_pool(mana![U]), P2]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.stack().count(), 0, "no permanent watches the mill");
        assert_eq!(game.player(p2).cards_in(crate::GRAVEYARD).count(), 5);
        assert_eq!(game.player(p2).cards_in(crate::LIBRARY).count(), 7);
        Ok(())
    }
}
