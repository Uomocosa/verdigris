use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 119.9. Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such
/// abilities are treated as though they are written, “Whenever a source causes [a player] to gain
/// life, . . . .” If a player gains 0 life, no life gain event has occurred, and these abilities
/// won’t trigger.
pub fn r119_9_life_gain_triggers(
    mut gains: MessageReader<Did<events::GainLife>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for gain in gains.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**gain, sources.iter(), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "GainLife",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn setting_a_players_life_total_up_puts_a_counter_on_pridemate() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AJANIS_PRIDEMATE])
                .hand([BLESSED_WIND])
                .life(18)
                .mana_pool(mana![7, W, W]),
            P2,
        ]);
        let [pridemate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AJANIS_PRIDEMATE)?;
        let [wind] = game.player(p1).cards_in(HAND).exactly::<1>(BLESSED_WIND)?;
        game.play([
            p1.cast(wind).targeting(p1).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p1), 20);
        assert_eq!(
            game.get::<counters::Counters>(pridemate).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        Ok(())
    }
}
