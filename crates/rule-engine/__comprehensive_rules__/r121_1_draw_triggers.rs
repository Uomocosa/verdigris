use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};
use magic_vocabulary::logic::event_args::EventArgs;

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 121.1. A player draws a card by putting the top card of their library into their hand. This
/// is done as a turn-based action during each player’s draw step. It may also be done as part of
/// a cost or effect of a spell or ability.
///
/// # See also
///
/// 121.2. Cards may only be drawn one at a time. If a player is instructed to draw multiple
/// cards, that player performs that many individual card draws.
///
/// # Notes
///
/// The performer writes one `Did<Draw>` per card actually drawn, each naming that card in
/// `drawn`, so a "whenever you draw a card" ability triggers once per card. A draw replaced by
/// another effect never happens and writes no `Did`, and a draw from an empty library draws no
/// card, so neither triggers. The drawn card is also a trigger source, so an ability that
/// states it functions in hand sees its own draw: 113.6b “An ability that states which zones
/// it functions in functions only from those zones.” An ability that states no zone keeps
/// 113.6's default, “Abilities of all other objects usually function only while that object
/// is on the battlefield”, so a drawn Jace's Erasure does not trigger on its own draw; the
/// gate is `Rules::triggered_ability_functions_in_zone`, asked by every `push_provided`.
pub fn r121_1_draw_triggers(
    mut draws: MessageReader<Did<events::Draw>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for draw in draws.read() {
        count = count.saturating_add(1);
        let drawn_cards = (**draw)
            .arg(events::Draw::DRAWN)
            .and_then(|value| value.entities())
            .unwrap_or_default();
        queue.push_provided(&**draw, sources.iter().chain(drawn_cards), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "Draw",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::MAY;
    use crate::actions;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn drawing_for_turn_triggers_jaces_erasure_once() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([JACES_ERASURE]).library([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER]),
            P2,
        ]);
        let [jace] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACES_ERASURE)?;
        let _ = jace;
        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        assert_eq!(
            game.stack().count(),
            1,
            "one draw puts one Jace's Erasure trigger on the stack"
        );
        let mut idle_ticks = 0;
        while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
            match game.pending_choice() {
                Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                    game.play([p1.accept()])?;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(_)) if game.target_choice().is_some() => {
                    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    if game.priority().holder.is_some() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        game.tick();
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 11);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 1);
        Ok(())
    }

    #[test]
    fn drawing_jaces_erasure_itself_triggers_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.library([JACES_ERASURE, GRIZZLY_BEARS, LIGHTNING_BOLT]),
            P2,
        ]);
        let [jace] = game.player(p1).cards_in(LIBRARY).exactly::<1>(JACES_ERASURE)?;
        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.moved(jace).to(HAND).of(p1));
        let mut idle_ticks = 0;
        while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
            match game.pending_choice() {
                Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                    game.play([p1.accept()])?;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(_)) if game.target_choice().is_some() => {
                    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    if game.priority().holder.is_some() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        game.tick();
        assert_eq!(
            game.player(p2).cards_in(LIBRARY).count(),
            12,
            "a card drawn into hand does not trigger its own battlefield ability"
        );
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        Ok(())
    }
}
