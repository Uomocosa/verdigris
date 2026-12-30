use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn eval_has(
    answers: &rules::Rules,
    component: &rules::ComponentRef,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let Some(subject) = viewpoint else {
        return false;
    };
    let Ok(found) = answers.entities.get(subject) else {
        return false;
    };
    if look_back && let Some(last_known) = found.get::<zones::LastKnown>() {
        if *component == rules::ComponentRef::of::<cards::Creature>() {
            return last_known.characteristics.on_battlefield
                && last_known.characteristics.types.contains(&cards::CardType::Creature);
        }
        if *component == rules::ComponentRef::of::<cards::OnBattlefield>() {
            return last_known.characteristics.on_battlefield;
        }
    }
    if *component == rules::ComponentRef::of::<cards::OnBattlefield>()
        && !found.contains::<cards::PhasedOut>()
        && !found.contains::<cards::PhasedOutIndirectly>()
        && found
            .get::<zones::InZone>()
            .is_some_and(|zone| answers.zones.contains(zones::ZoneName::Battlefield, **zone))
    {
        bevy::log::trace!(
            target: "verdigris::109.2",
            subject = ?subject,
            "permanent by its zone: the OnBattlefield marker is written by the layer pass (613.1), after r611_3a reads filters in the settle pass that performs its move"
        );
        return true;
    }
    rules::ComponentTable::has(component.id, &found)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_has;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [_p1, p2]) = MockGame::new([P1, P2.battlefield_tapped([GRIZZLY_BEARS])]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_has(
                    &answers,
                    &rules::ComponentRef::of::<cards::Tapped>(),
                    Some(*bears),
                    true
                ));
                assert!(!eval_has(
                    &answers,
                    &rules::ComponentRef::of::<cards::Tapped>(),
                    None,
                    true
                ));
            })
            .unwrap();
        Ok(())
    }
}
