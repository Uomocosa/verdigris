use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::abilities;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

/// 119.9. Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such
/// abilities are treated as though they are written, “Whenever a source causes [a player] to gain
/// life, . . . .” If a player gains 0 life, no life gain event has occurred, and these abilities
/// won’t trigger.
pub fn r119_9_life_gain_triggers(
    mut gains: MessageReader<Did<events::GainLife>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<
        (Entity, &cards::Controller, &cards::CardDefinition),
        With<cards::OnBattlefield>,
    >,
    players: players::Players,
    answers: rules::Rules,
) {
    let gains: Vec<events::GainLife> = gains.read().map(|gain| **gain).collect();
    if gains.is_empty() {
        return;
    }
    let players_in_game: Vec<players::PlayerId> =
        players.still_in_the_game().iter().map(|player| player.id).collect();
    let mut triggers = Vec::new();
    for (source, controller, _) in sources.iter() {
        for ability in &answers.characteristics(source).triggered_abilities {
            let abilities::TriggerEvent::GainLife(who) = &ability.event else {
                continue;
            };
            let affected = who.resolve(Some(**controller), &players_in_game);
            for gain in &gains {
                if affected.contains(&gain.player) {
                    triggers.push((source, ability.clone()));
                }
            }
        }
    }
    for (source, ability) in triggers {
        queue.push_checked(source, None, ability, &answers);
    }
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
