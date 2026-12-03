use crate::events;
use bevy::prelude::{MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::players;

/// 119.5. If an effect sets a player’s life total to a specific number, the player gains or loses
/// the necessary amount of life to end up with the new total.
pub fn r119_5_set_life_total(
    mut settings: MessageReader<Resolve<events::SetLifeTotal>>,
    mut gains: MessageWriter<Attempt<events::GainLife>>,
    mut losses: MessageWriter<Attempt<events::LoseLife>>,
    mut did_settings: MessageWriter<Did<events::SetLifeTotal>>,
    lives: Query<&players::Life>,
) {
    for setting in settings.read() {
        let Ok(life) = lives.get(*setting.player) else {
            continue;
        };
        let Some(difference) = i64::from(setting.total).checked_sub(i64::from(**life)) else {
            continue;
        };
        if difference > 0
            && let Ok(amount) = u32::try_from(difference)
        {
            gains.write(Attempt(events::GainLife {
                player: setting.player,
                amount,
            }));
            did_settings.write(Did(**setting));
        } else if difference < 0
            && let Ok(amount) = u32::try_from(difference.unsigned_abs())
        {
            losses.write(Attempt(events::LoseLife {
                player: setting.player,
                amount,
            }));
            did_settings.write(Did(**setting));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn blessed_wind_raises_a_player_at_18_life_to_20() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BLESSED_WIND]).mana_pool(mana![7, W, W]),
            P2.life(18),
        ]);
        let [blessed_wind] = game.player(p1).cards_in(HAND).exactly::<1>(BLESSED_WIND)?;
        game.play([
            p1.cast(blessed_wind).targeting(p2).end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn blessed_wind_lowers_a_player_at_25_life_to_20() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BLESSED_WIND]).mana_pool(mana![7, W, W]),
            P2.life(25),
        ]);
        let [blessed_wind] = game.player(p1).cards_in(HAND).exactly::<1>(BLESSED_WIND)?;
        game.play([
            p1.cast(blessed_wind).targeting(p2).end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn blessed_wind_cannot_make_a_player_lose_life_who_cant_lose_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BLESSED_WIND])
                .battlefield([TEST_CANT_LOSE_LIFE])
                .mana_pool(mana![7, W, W])
                .life(25),
            P2,
        ]);
        let [blessed_wind] = game.player(p1).cards_in(HAND).exactly::<1>(BLESSED_WIND)?;
        game.play([
            p1.cast(blessed_wind).targeting(p1).end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.life(p1), 25);
        Ok(())
    }
}
