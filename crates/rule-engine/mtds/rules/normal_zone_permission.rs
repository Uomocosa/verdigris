use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn normal_zone_permission(
    answers: &rules::Rules,
    spell: Entity,
    caster: players::PlayerId,
) -> bool {
    let in_zone_of_caster = |zone_name: zones::ZoneName| {
        answers.entities.get(spell).ok().and_then(|found| found.get::<zones::InZone>()).is_some_and(
            |in_zone| {
                answers.zones.get(**in_zone).is_ok_and(|(_, name, owner)| {
                    *name == zone_name && owner.is_some_and(|owner| ***owner == *caster)
                })
            },
        )
    };
    if in_zone_of_caster(zones::ZoneName::Hand) {
        return true;
    }
    let is_commander =
        answers.entities.get(spell).is_ok_and(|found| found.get::<cards::Commander>().is_some());
    bevy::log::trace!(
        target: "verdigris::903.8",
        ?spell,
        caster = ?caster,
        is_commander,
        in_command_zone = in_zone_of_caster(zones::ZoneName::Command),
        in_hand = in_zone_of_caster(zones::ZoneName::Hand),
        "normal zone permission for a cast"
    );
    if is_commander && in_zone_of_caster(zones::ZoneName::Command) {
        return true;
    }
    let event = events::Cast { spell, caster };
    answers.waived(
        &event,
        rules::Target::Restriction(events::cast::NOT_IN_HAND),
        false,
        None,
    )
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::stack;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::RAVENS_CRIME;
    use crate::testing::TEST_GRAVEYARD_PERMISSION;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use bevy::ecs::system::RunSystemOnce;

    use super::normal_zone_permission;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.graveyard([THINK_TWICE, RAVENS_CRIME])
                .hand([GRIZZLY_BEARS])
                .commanders([GRIZZLY_BEARS])
                .command_zone([THINK_TWICE]),
            P2,
        ]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [plain] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(THINK_TWICE)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(normal_zone_permission(&answers, *bears, p1.id));
                assert!(
                    !normal_zone_permission(&answers, *think_twice, p1.id),
                    "702.34a/118.9: flashback's permission carries its own alternative cost (.by), so it allows no cast for the mana cost from the graveyard"
                );
                assert!(
                    normal_zone_permission(&answers, *ravens_crime, p1.id),
                    "702.81a: retrace's plain permission (.with an additional cost) allows a normal cast from the graveyard"
                );
                assert!(
                    normal_zone_permission(&answers, *commander, p1.id),
                    "903.8: a player may cast a commander they own from the command zone"
                );
                assert!(
                    !normal_zone_permission(&answers, *plain, p1.id),
                    "903.8: a card in the command zone that is not a commander may not be cast from there"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn plain_graveyard_permission_allows_mana_cast_of_a_flashback_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_GRAVEYARD_PERMISSION])
                .graveyard([THINK_TWICE])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [_permission] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_GRAVEYARD_PERMISSION)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1
            .cast_in_form(think_twice, magic_vocabulary::terms::CastForm::Normal)
            .decline()])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![1],
            "601.2f: the mana cost {{1}}{{U}} is paid, not the {{2}}{{U}} flashback cost"
        );
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        assert!(
            game.app.world().get::<stack::CastWithAlternativeCost>(*on_stack).is_none(),
            "702.34a: cast for the mana cost under the plain permission, not by paying the flashback cost"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(
            game.moved(think_twice).to(GRAVEYARD).of(p1),
            "702.34a: no flashback cost was paid, so the card is put into the graveyard, not exiled"
        );
        assert!(!game.card(think_twice).is_in(EXILE).of(p1));
        Ok(())
    }
}
