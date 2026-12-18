use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, MessageWriter, Query};

use crate::Did;
use crate::cards;
use crate::events;
use crate::players;
use crate::stack;
use crate::zones;

#[derive(SystemParam)]
pub struct CostPayment<'w, 's> {
    pub announcer: stack::CostAnnouncer<'w>,
    pub did_activations: MessageWriter<'w, Did<events::Activate>>,
    pub in_zones: Query<'w, 's, &'static zones::InZone>,
    pub zones: zones::ZoneLookup<'w, 's>,
    pub pools: Query<'w, 's, &'static mut cards::ManaPool>,
}

#[atomic_delegates]
impl CostPayment<'_, '_> {
    pub fn pay_total_cost(
        &mut self,
        commands: &mut Commands,
        object: Entity,
        unpaid: &stack::UnpaidCost,
        player: players::PlayerId,
        ability: Option<&stack::AbilityOnStack>,
        paid_parts: Option<&stack::UnpaidCastCostParts>,
    ) -> bool {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::HAND;
    use crate::cards;
    use crate::cost;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;

    use super::CostPayment;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let object = *bolt;
        let unpaid = stack::UnpaidCost {
            mana: cost![R],
            permanent: None,
            self_cost: None,
        };
        let paid = game
            .app
            .world_mut()
            .run_system_once(
                move |mut payment: CostPayment<'_, '_>, mut commands: Commands| {
                    payment.pay_total_cost(&mut commands, object, &unpaid, p1.id, None, None)
                },
            )
            .unwrap();
        assert!(paid);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
