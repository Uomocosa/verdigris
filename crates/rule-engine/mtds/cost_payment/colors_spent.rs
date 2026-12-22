use crate::cards;
use crate::players;
use crate::stack;

pub fn colors_spent(
    payment: &mut stack::CostPayment<'_, '_>,
    player: players::PlayerId,
    mana: cards::Cost,
) -> Option<stack::ColorsOfManaSpent> {
    let mut pool = payment.pools.get_mut(*player).ok()?;
    let before = *pool;
    if !pool.pay(mana) {
        return None;
    }
    let spent = cards::ManaPool {
        white: before.white.saturating_sub(pool.white),
        blue: before.blue.saturating_sub(pool.blue),
        black: before.black.saturating_sub(pool.black),
        red: before.red.saturating_sub(pool.red),
        green: before.green.saturating_sub(pool.green),
        colorless: before.colorless.saturating_sub(pool.colorless),
    };
    bevy::log::trace!(
        target: "verdigris::601.2h",
        ?spent,
        "mana spent from the pool for this spell (702.44a counts its colors)"
    );
    Some(stack::ColorsOfManaSpent(spent))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::cost;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;

    use super::colors_spent;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R, G]), P2]);
        let spent = game
            .app
            .world_mut()
            .run_system_once(move |mut payment: stack::CostPayment<'_, '_>| {
                colors_spent(&mut payment, p1.id, cost![R])
            })
            .unwrap();
        assert_eq!(spent, Some(stack::ColorsOfManaSpent(mana![R])));
        assert_eq!(game.mana_pool(p1), mana![G]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert!(game.card(bolt).is_in(HAND).of(p1));
        Ok(())
    }
}
