use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, Has, MessageWriter, Query};

use crate::Did;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;

type ReturnedCandidates<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static cards::Controller>,
        Option<&'static cards::Owner>,
        Has<cards::Attacking>,
        Has<cards::Blocked>,
    ),
>;

#[derive(SystemParam)]
pub struct CostPayment<'w, 's> {
    pub announcer: stack::CostAnnouncer<'w>,
    pub did_activations: MessageWriter<'w, Did<events::Activate>>,
    pub chosen_tap_others: Query<'w, 's, (Option<&'static cards::Controller>, Has<cards::Tapped>)>,
    pub chosen_returned: ReturnedCandidates<'w, 's>,
    pub in_zones: Query<'w, 's, &'static zones::InZone>,
    pub zones: zones::ZoneLookup<'w, 's>,
    pub pools: Query<'w, 's, &'static mut cards::ManaPool>,
}

#[atomic_delegates]
impl CostPayment<'_, '_> {
    pub fn pay_cast_cost_parts(
        &mut self,
        commands: &mut Commands,
        object: Entity,
        player: players::PlayerId,
        paid_parts: &stack::UnpaidCastCostParts,
        cause: rules::EventId,
    ) {
    }
    pub fn pay_total_cost(
        &mut self,
        commands: &mut Commands,
        object: Entity,
        unpaid: &stack::UnpaidCost,
        player: players::PlayerId,
        ability: Option<&stack::AbilityOnStack>,
        paid_parts: Option<&stack::UnpaidCastCostParts>,
        tap_others: Option<&stack::TapOthersChosen>,
        returned: Option<&stack::ReturnedChosen>,
        materials: Option<&stack::ExiledMaterialsChosen>,
    ) -> bool {
    }
    pub fn run_special_action<E: magic_vocabulary::logic::event::Event>(
        run: &mut stack::SpecialActionRun<
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            '_,
            E,
        >,
        card: Entity,
        player: players::PlayerId,
        event: E,
        keyword: magic_vocabulary::terms::KeywordId,
        legality_of: fn(&rules::Rules, Entity, players::PlayerId) -> rules::Legality,
        rejection: fn(Entity) -> actions::Rejected,
        cannot_log: &'static str,
        cannot_pay_log: &'static str,
    ) {
    }
    pub fn colors_spent(
        &mut self,
        player: players::PlayerId,
        mana: cards::Mana,
    ) -> Option<stack::ColorsOfManaSpent> {
    }
    #[must_use]
    pub fn return_still_payable(
        &self,
        chosen: stack::ReturnedChosen,
        player: players::PlayerId,
    ) -> bool {
    }
    #[must_use]
    pub fn tap_others_still_payable(
        &self,
        chosen: &stack::TapOthersChosen,
        player: players::PlayerId,
    ) -> bool {
    }
    pub fn return_the_chosen(&mut self, chosen: stack::ReturnedChosen, cause: rules::EventId) {}
    pub fn exile_materials(
        &mut self,
        chosen: &stack::ExiledMaterialsChosen,
        cause: rules::EventId,
    ) -> Vec<Entity> {
    }
    #[must_use]
    pub fn materials_still_payable(
        &self,
        chosen: &stack::ExiledMaterialsChosen,
        spec: &magic_vocabulary::terms::ExileMaterials,
        player: players::PlayerId,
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
            tap_others: None,
            exile_materials: None,
        };
        let paid = game
            .app
            .world_mut()
            .run_system_once(
                move |mut payment: CostPayment<'_, '_>, mut commands: Commands| {
                    payment.pay_total_cost(
                        &mut commands,
                        object,
                        &unpaid,
                        p1.id,
                        None,
                        None,
                        None,
                        None,
                        None,
                    )
                },
            )
            .unwrap();
        assert!(paid);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
