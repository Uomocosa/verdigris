use bevy::prelude::{Entity, MessageWriter};

use crate::Attempt;
use crate::EXILE;
use crate::events;
use crate::rules;
use crate::stack;

pub fn exile_materials(
    payment: &mut stack::CostPayment<'_, '_>,
    chosen: &stack::ExiledMaterialsChosen,
    cause: rules::EventId,
) -> Vec<Entity> {
    let Some(exile) = payment.zones.find(EXILE, None) else {
        return Vec::new();
    };
    let announcer: &mut MessageWriter<Attempt<events::MoveToZone>> =
        &mut payment.announcer.zone_moves;
    let mut exiled = Vec::new();
    for material in &chosen.objects {
        if let Ok(in_zone) = payment.in_zones.get(*material) {
            exiled.push(*material);
            announcer.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: *material,
                from: Some(**in_zone),
                to: exile,
                cause,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                library_position: None,
                then: None,
            }));
        }
    }
    exiled
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::events;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;

    use super::exile_materials;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([SKY_SKIFF]).graveyard([BONESPLITTER]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bonesplitter] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BONESPLITTER)?;
        let materials = vec![*skiff, *bonesplitter];
        let chosen = stack::ExiledMaterialsChosen {
            objects: materials.clone(),
        };
        let exiled = game
            .app
            .world_mut()
            .run_system_once(move |mut payment: stack::CostPayment<'_, '_>| {
                exile_materials(&mut payment, &chosen, rules::EventId("601.2h/pay"))
            })
            .unwrap();
        assert_eq!(exiled, materials, "both chosen materials were exiled");
        game.tick();
        game.tick();
        let exile = game.zone_entity(p1, EXILE).expect("the exile zone");
        let exiled = |material: bevy::prelude::Entity| {
            game.get::<zones::LeftZone>(material).is_some_and(|left| {
                game.get::<zones::InZone>(*left).is_some_and(|zone| *zone == exile)
            })
        };
        assert!(exiled(*skiff), "the chosen permanent material was exiled");
        assert!(
            exiled(*bonesplitter),
            "the chosen graveyard material was exiled"
        );
        assert!(
            materials.iter().all(|material| exiled(*material)),
            "every chosen material was exiled"
        );
        assert_eq!(
            game.did_rows::<events::MoveToZone>()
                .iter()
                .filter(|row| row.arg == *events::MoveToZone::OBJECT)
                .count(),
            2
        );
        Ok(())
    }
}
