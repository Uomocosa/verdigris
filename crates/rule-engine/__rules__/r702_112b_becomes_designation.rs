use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::Entity;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::zones;

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
pub fn r702_112b_becomes_designation() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::BecomeDesignation>::resolved_by(becomes_designation).chain()
}

fn becomes_designation(
    mut becoming: MessageReader<Resolve<events::BecomeDesignation>>,
    mut did: MessageWriter<Did<events::BecomeDesignation>>,
    mut commands: Commands,
    mut designated: Query<&mut cards::Designations>,
    left: Query<(), With<zones::LeftZone>>,
) {
    let mut fresh: std::collections::BTreeMap<Entity, cards::Designations> =
        std::collections::BTreeMap::new();
    for event in becoming.read() {
        if left.get(event.object).is_ok() {
            bevy::log::debug!(
                target: "verdigris::702.112b",
                object = ?event.object,
                designation = ?event.designation,
                "object left the battlefield, so it is not a permanent and cannot become designated"
            );
            continue;
        }
        if let Ok(mut held) = designated.get_mut(event.object) {
            held.insert(event.designation);
        } else {
            fresh.entry(event.object).or_default().insert(event.designation);
        }
        did.write(Did(**event));
    }
    for (object, held) in fresh {
        commands.entity(object).insert(held);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::HARNESSED;
    use crate::RENOWNED;
    use crate::SOLVED;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn renown_gives_the_attacker_the_renowned_designation() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TOPAN_FREEBLADE]), P2]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([freeblade]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.get::<cards::Designations>(freeblade).is_some_and(|held| held.contains(RENOWNED))
        );
        Ok(())
    }

    #[test]
    fn infinity_ability_does_not_trigger_while_not_harnessed() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([THE_MIND_STONE, GRIZZLY_BEARS]), P2]);
        let [mind_stone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THE_MIND_STONE)?;
        let [grizzly_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        assert!(
            !game
                .get::<cards::Designations>(mind_stone)
                .is_some_and(|held| held.contains(HARNESSED)),
            "701.64b: not harnessed"
        );
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "702.186b: no infinity ability"
        );
        assert!(
            game.card(grizzly_bears).is_in(BATTLEFIELD).of(p1),
            "702.186b: nothing was exiled and returned"
        );
        Ok(())
    }

    #[test]
    fn infinity_ability_triggers_while_harnessed() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THE_MIND_STONE, GRIZZLY_BEARS]).mana_pool(mana![5, W]),
            P2,
        ]);
        let [mind_stone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THE_MIND_STONE)?;
        let [grizzly_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.activate_ability(mind_stone.activated_ability()).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.last_rejection().is_none());
        assert!(
            game.get::<cards::Designations>(mind_stone)
                .is_some_and(|held| held.contains(HARNESSED)),
            "701.64a: harness makes the permanent harnessed"
        );
        for _ in 0..200 {
            if game.target_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.trigger_sources().contains(&mind_stone.into()),
            "702.186b: the harnessed permanent's infinity ability triggers at your end step"
        );
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([*grizzly_bears])),
            "702.186b: another nonland permanent you control is the only legal target"
        );
        game.play([TestPlayerActions::of(p1).targeting(grizzly_bears)])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        let [returned_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.card(returned_bears).is_in(BATTLEFIELD).of(p1));
        assert!(
            *returned_bears != *grizzly_bears,
            "702.186b: the target was exiled and returned as a new object"
        );
        Ok(())
    }

    #[test]
    fn case_becomes_solved_at_your_end_step_when_its_condition_holds() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CASE_OF_THE_CRIMSON_PULSE]), P2]);
        let [case] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.pass_priority_all()?;
        assert!(
            game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
            "719.3a: an empty hand at your end step solves the Case"
        );
        Ok(())
    }

    #[test]
    fn case_is_not_solved_at_your_end_step_when_its_condition_fails() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).battlefield([CASE_OF_THE_CRIMSON_PULSE]),
            P2,
        ]);
        let [case] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.pass_priority_all()?;
        assert!(
            !game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
            "719.3a: a card in hand at your end step does not solve the Case"
        );
        game.play([p1.end_turn()])?;
        for _ in 0..200 {
            if game.trigger_sources().contains(&case.into()) {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            !game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
            "702.169a: still not solved at the next upkeep"
        );
        assert!(
            !game.trigger_sources().contains(&case.into()),
            "702.169a: not solved, no ability"
        );
        Ok(())
    }

    #[test]
    fn solved_triggered_ability_triggers_at_your_upkeep() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CASE_OF_THE_CRIMSON_PULSE]), P2]);
        let [case] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CASE_OF_THE_CRIMSON_PULSE)?;
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.pass_priority_all()?;
        assert!(
            game.get::<cards::Designations>(case).is_some_and(|held| held.contains(SOLVED)),
            "719.3a: solved at the first end step"
        );
        game.play([p1.end_turn()])?;
        for _ in 0..200 {
            if game.trigger_sources().contains(&case.into()) {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.trigger_sources().contains(&case.into()),
            "702.169c: the solved ability triggers at your upkeep"
        );
        game.pass_priority_all()?;
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            2,
            "702.169c: discard your hand (none), then draw two cards"
        );
        Ok(())
    }
}
